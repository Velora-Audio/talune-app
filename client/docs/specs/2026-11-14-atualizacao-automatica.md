# Spec: atualização automática assinada

Data: 2026-11-14. Branch `feat/updater`. ADR `docs/adr/0003-atualizacao-automatica-assinada.md`.

## Capability Map aprovada

| module id | Responsabilidade | Depende de |
|---|---|---|
| updater-shell | checagem, download e instalação conduzidos pelo Rust, com estado por evento | `tauri-plugin-updater`, `client_info` (plataforma), fila (trava de reprodução) |
| updater-ui | exibir estado e enviar intenções em Configurações → Sobre, pt-BR/en/es | updater-shell (comandos/evento) |
| updater-release | assinar artefatos NSIS+MSI e publicar fragmentos + `latest.json` por plataforma | workflows `release-windows`/`release-macos`/`updater-manifest`, secrets de assinatura |

Build order: updater-shell → updater-ui → updater-release. Fora do escopo: catálogo, auth, fila, decode, tokens, MSIX/Store, Flatpak, Linux.

## Objective

Hoje a atualização é manual (instalador baixado fora do app). Sucesso: com
`TAURI_SIGNING_PRIVATE_KEY*` no CI, o app verifica sozinho (30 s após abrir e
a cada 6 h), baixa sozinho só com o auto ligado (padrão) e sem reprodução
(guarda os bytes e mostra `pronto`), instala só pelo botão "Instalar e
reiniciar" e, no macOS, relança só pelo botão "Reiniciar agora"; sem secret, o
build local segue sem assinatura e o updater recusa o artefato.

## Contexto verificado no código

- `src-tauri/src/commands/mod.rs`: comandos são intenções 1:1; `client_info` devolve `plataforma` de `std::env::consts::OS` (sem `plugin-os`, spec `2026-11-06-janela-personalizada.md`).
- `src-tauri/src/engine.rs:114`: `fake_enabled()` via `TALUNE_FAKE=1`; `queue_status_of_pipe()` expõe `is_playing`.
- `src-tauri/capabilities/main.json` + teste `capability_grants_exactly_the_declared_commands` (`src-tauri/src/lib.rs:437`): permissão `allow-*` por comando, na ordem de `src-tauri/commands.rs`.
- `src/routes/Settings.svelte`: seção Sobre só com `sobre.versao`; padrões de `SettingRow`/`SettingToggle`/`Botao` e `role="status"` vindos do scrobble.
- `src/lib/i18n/idioma.test.ts:123-129`: paridade total de chaves pt-BR/en/es.
- `src/lib/ipc/boundary.test.ts`: sem `fetch`/`XMLHttpRequest`/`WebSocket` em `commands.ts`; CSP sem host externo.
- Workflows `release-windows.yml`/`release-macos.yml`: dispatch na `main`, anexam no `talune-app` com `TALUNE_RELEASE_TOKEN` e sobem um fragmento da própria plataforma (`latest-windows.json` / `latest-darwin.json`); `updater-manifest.yml` (conclusão dos dois, ou dispatch com `tag`) funde os fragmentos em `latest.json` do zero, sem merge incremental.

## Base oficial Tauri 2 (pesquisa)

- `tauri-plugin-updater` 2.14.1 (MIT OR Apache-2.0, docs.rs): `UpdaterExt::updater()` / `updater_builder()`, `Updater::check() -> Option<Update>`, `Update::download(on_chunk, on_finish) -> Vec<u8>`, `Update::install(&bytes)` (verifica antes de instalar); assinatura minisign verificada antes de instalar.
- `target()`: chave de plataforma do `latest.json`. Sem alvo customizado, o plugin procura `{os}-{arch}-{bundle_type}` e depois `{os}-{arch}`: no Windows, `windows-x86_64-nsis` / `windows-x86_64-msi` vencem a genérica `windows-x86_64`, então cada instalação atualiza pelo mesmo tipo de instalador.
- Windows: `install` sai do processo e lança o instalador passivo (janela pequena com progresso, sem interação); `restart_after_install` padrão true relança o app. macOS/Linux: instalar exige relançar o app (`tauri::process::restart`).
- Artefatos com `bundle.createUpdaterArtifacts: true`: `*-setup.nsis.zip` (+`.sig`) e `*.msi.zip` (+`.sig`) no Windows, `*.app.tar.gz` (+`.sig`) no macOS. MSI/DMG seguem para instalação manual.
- `latest.json` (formato v2): `{ version, notes, pub_date, platforms: { "<alvo>": { url, signature } } }`.
- `bundle.windows.nsis.installMode` padrão `currentUser` (declarado explícito, sem mudar o diretório); MSI (WiX) instala per-machine em `Program Files` e exige admin/UAC na atualização. `plugins.updater.windows.installMode: passive` é o padrão, declarado explícito.

## Desenho

### Shell (`src-tauri/src/updater.rs`, comandos em `src-tauri/src/commands/mod.rs`)

Estado `UpdaterEstado { fase, versao, notas, progresso, erro, automatico }`,
fases `ocioso | verificando | disponivel | baixando | pronto | reiniciar | erro | atualizado`,
evento `talune://updater-status`. Funções puras testadas:
`estado_inicial`, `progresso_de`, `deve_baixar_automatico(automatico, tocando)`,
`silencioso(motivo)`.

- `updater_estado` / `updater_verificar` / `updater_baixar_instalar` /
  `updater_instalar` / `updater_reiniciar` / `updater_adiar` /
  `updater_auto_get` / `updater_auto_set`; lista em
  `src-tauri/commands.rs` + `allow-updater-*` na capability, na ordem.
- `verificar_agora`: publica `verificando`; com `TALUNE_FAKE=1` responde
  `atualizado` sem rede; sem update responde `atualizado`; endpoint sem
  `latest.json` ou plataforma ausente (`ReleaseNotFound`, `TargetNotFound`,
  `TargetsNotFound`) responde `atualizado` silencioso, sem alerta; com update
  guarda o `Update` pendente, publica `disponivel` e, se auto ligado e sem
  reprodução (`queue_status_of_pipe`, erro = assume tocando), só baixa
  (`download`, guarda os bytes, publica `pronto`). O modo automático nunca
  instala.
- `baixar_instalar` (botão "Baixar e instalar", consentimento explícito):
  usa o pacote guardado ou baixa de novo com progresso, depois instala.
- `instalar_agora` (botão "Instalar e reiniciar", só com `pronto`): instala
  os bytes guardados; sem bytes, cai no fluxo de `baixar_instalar`. Antes de
  instalar, o shell encerra o sidecar (`shutdown_engine`) para não travar o
  arquivo. No Windows o processo sai ao lançar o instalador; no macOS publica
  `reiniciar`.
- `reiniciar` (botão "Reiniciar agora", com `reiniciar`): encerra o sidecar
  e relança o app (`tauri::process::restart`).
- `adiar`: limpa o pendente e os bytes, volta a `ocioso`; o próximo ciclo (6 h) oferece de novo.
- Preferência `automatico` (padrão ligado) em `updater.json` no `app_config_dir`,
  restaurada no `setup`; ciclo periódico `30 s → 6 h → …` via `ciclo_periodico`.
- Plugin registrado com `tauri_plugin_updater::Builder::new().build()`;
  config em `tauri.conf.json` (`dialog: false`, endpoint do `talune-app`,
  `pubkey`, `windows.installMode: passive`, `bundle.windows.nsis.installMode:
  currentUser`, `createUpdaterArtifacts: true`). Sem permissão de updater na
  capability e sem toque na CSP: o WebView não chama o plugin (só
  comandos/evento) e o download é HTTP do Rust, fora do `connect-src`.
- Erros: `update_check_failed` / `update_install_failed` (retryable),
  `update_unavailable`; mensagem some do DTO, só `erro` com o código.

### UI (`src/lib/ipc/atualizador.svelte.ts`, Sobre)

- Classe `Atualizador` com deps injetáveis (`ler/verificar/baixar/instalar/reiniciar/adiar/definirAuto/assinar`),
  single-flight em `carregar`, `ocupado` contra duplo clique; wrappers
  `updater*` 1:1 em `commands.ts` + `onUpdaterStatus`.
- Sobre ganha o item `sobre.atualizacao` (busca por atualização/update/versão/download/instalar/reiniciar):
  `SettingToggle` do auto, `role="status"` com o texto da fase, `<progress>` no
  download, `Baixar e instalar` + `Depois` quando disponível, `Instalar e
  reiniciar` + `Depois` quando pronto, `Reiniciar agora` quando reiniciar,
  `Procurar atualizações` nos demais estados. i18n nas três línguas.
- A UI nunca decide: não compara versão, não agenda, não baixa, não instala,
  não reinicia.

### Release (workflows + `scripts/updater-latest.mjs` + `scripts/updater-manifest.mjs`)

- Build com `TAURI_SIGNING_PRIVATE_KEY` (+`_PASSWORD`) no env: o Tauri assina e
  gera `.sig` ao lado do artefato.
- `updater-latest.mjs --tag --platform --bundle-dir --version [--notes] [--in] --out`:
  lê o `.sig`, monta `url` do `talune-app` e grava a entrada da plataforma no
  fragmento (`--in` encadeia chaves no mesmo arquivo). Chaves: `windows-x86_64`
  (genérica, aponta para o NSIS), `windows-x86_64-nsis`, `windows-x86_64-msi`,
  `darwin-aarch64`, `darwin-x86_64`.
- Windows: sobe MSI + `*.msi.zip` + `.sig` + setup.exe + `.nsis.zip` + `.sig`,
  depois grava o fragmento `latest-windows.json` com as três chaves e sobe com
  `--clobber` (só ele escreve esse arquivo, sem corrida). macOS: sobe DMG +
  `.app.tar.gz` + `.sig`, depois grava `latest-darwin.json` com as duas chaves
  darwin apontando para o mesmo `.app.tar.gz` universal e sobe com `--clobber`.
- `updater-manifest.yml` (conclusão de `release-windows`/`release-macos`, ou
  dispatch com `tag`, `concurrency: { group: updater-manifest }`): baixa os
  fragmentos existentes do release, monta `latest.json` do zero com
  `updater-manifest.mjs` e sobe com `--clobber`. Sem fragmento o workflow
  falha; versão divergente entre fragmentos falha. Token
  `TALUNE_RELEASE_TOKEN`, o mesmo que os releases usam para escrever no
  `talune-app`.

## Decisão de reprodução (documentada)

Download automático não roda durante reprodução: o shell lê `is_playing` antes
de baixar sozinho e, se tocando (ou se o status falhar), mantém `disponivel`
para o próximo ciclo. O download compete por banda com o streaming; adiar
custa no máximo um ciclo. O botão `Baixar e instalar` é consentimento
explícito e ignora a trava. O modo automático nunca instala nem reinicia: a
instalação exige o botão `Instalar e reiniciar` e, no Windows, o instalador
passivo encerra o app e o relança (`restart_after_install` padrão); no macOS
o estado `reiniciar` pede o botão `Reiniciar agora`.

## Segurança

- Chave privada e senha fora de repos, em `C:\Users\gusmunix\.tauri\` (ACL só
  do dono); pública no `tauri.conf.json`; CI via secrets (só nomes em docs).
- Sem segredo em commit, log, fixture, doc ou DTO; notas do release vêm do
  corpo do release, sem token.
- Dependência nova `tauri-plugin-updater` é MIT/Apache-2.0 (permissiva).

## Testes

- Rust: transições puras (`src-tauri/src/updater.rs`); `silencioso` cobre
  release/plataforma ausente → sem alerta.
- Vitest: `atualizador.test.ts` (store com deps falsas, comandos 1:1, evento,
  instalar/reiniciar); `settings.test.ts` (linha do Sobre, deep link, busca);
  `scripts/updater-manifest.test.mjs` (fragmentos ausentes, um só, ambos,
  versão divergente) e `scripts/updater-latest.test.mjs` (chaves NSIS/MSI,
  assinatura ausente); paridade i18n cobre as chaves.

## Pendências / fora do escopo

- Publicar uma 1.1.1 de teste após a próxima release com o updater para validar
  o ciclo ponta a ponta (plano no PR).
- Cask com `auto_updates true` (mudança no `Velora-Audio/talune-app`, só quando
  a primeira versão com updater for publicada; ver checklist em
  `docs/distribuicao.md`).
- macOS é universal: o mesmo `.app.tar.gz` serve Intel e Apple Silicon, então
  as duas chaves darwin apontam para ele; produto segue arm64-first no cask.
- Linux/mobile: sem updater (sem engine empacotada / sem canal de bundle).
