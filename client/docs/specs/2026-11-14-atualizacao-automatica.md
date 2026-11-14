# Spec: atualização automática assinada

Data: 2026-11-14. Branch `feat/updater`. ADR `docs/adr/0003-atualizacao-automatica-assinada.md`.

## Capability Map aprovada

| module id | Responsabilidade | Depende de |
|---|---|---|
| updater-shell | checagem, download e instalação conduzidos pelo Rust, com estado por evento | `tauri-plugin-updater`, `client_info` (plataforma), fila (trava de reprodução) |
| updater-ui | exibir estado e enviar intenções em Configurações → Sobre, pt-BR/en/es | updater-shell (comandos/evento) |
| updater-release | assinar artefatos e publicar `latest.json` por plataforma | workflows `release-windows`/`release-macos`, secrets de assinatura |

Build order: updater-shell → updater-ui → updater-release. Fora do escopo: catálogo, auth, fila, decode, tokens, MSIX/Store, Flatpak, Linux.

## Objective

Hoje a atualização é manual (instalador baixado fora do app). Sucesso: com
`TAURI_SIGNING_PRIVATE_KEY*` no CI, o app verifica sozinho (30 s após abrir e
a cada 6 h), baixa com consentimento implícito (auto ligado, sem reprodução)
ou explícito (botão), instala sem reiniciar sozinho e mostra tudo em Sobre;
sem secret, o build local segue sem assinatura e o updater recusa o artefato.

## Contexto verificado no código

- `src-tauri/src/commands/mod.rs`: comandos são intenções 1:1; `client_info` devolve `plataforma` de `std::env::consts::OS` (sem `plugin-os`, spec `2026-11-06-janela-personalizada.md`).
- `src-tauri/src/engine.rs:114`: `fake_enabled()` via `TALUNE_FAKE=1`; `queue_status_of_pipe()` expõe `is_playing`.
- `src-tauri/capabilities/main.json` + teste `capability_grants_exactly_the_declared_commands` (`src-tauri/src/lib.rs:437`): permissão `allow-*` por comando, na ordem de `src-tauri/commands.rs`.
- `src/routes/Settings.svelte`: seção Sobre só com `sobre.versao`; padrões de `SettingRow`/`SettingToggle`/`Botao` e `role="status"` vindos do scrobble.
- `src/lib/i18n/idioma.test.ts:123-129`: paridade total de chaves pt-BR/en/es.
- `src/lib/ipc/boundary.test.ts`: sem `fetch`/`XMLHttpRequest`/`WebSocket` em `commands.ts`; CSP sem host externo.
- Workflows `release-windows.yml`/`release-macos.yml`: dispatch na `main`, anexam no `talune-app` com `TALUNE_RELEASE_TOKEN`; mac ainda sem `tag` nem etapa de anexo.

## Base oficial Tauri 2 (pesquisa)

- `tauri-plugin-updater` 2.14.1 (MIT OR Apache-2.0, docs.rs): `UpdaterExt::updater()`, `Updater::check() -> Option<Update>`, `Update::download_and_install(on_chunk, on_finish)`, `Update::install`; assinatura minisign verificada antes de instalar.
- `target()`: chave de plataforma do `latest.json` (`windows-x86_64`, `darwin-aarch64`, `darwin-x86_64`).
- Windows: `install` sai do processo e lança o NSIS passivo (reinicia sozinho, `restart_after_install` padrão true). macOS/Linux: instalar exige relançar o app.
- Artefatos com `bundle.createUpdaterArtifacts: true`: `*-setup.nsis.zip` (+`.sig`) no Windows, `*.app.tar.gz` (+`.sig`) no macOS. MSI/DMG seguem para instalação manual.
- `latest.json` (formato v2): `{ version, notes, pub_date, platforms: { "<alvo>": { url, signature } } }`.

## Desenho

### Shell (`src-tauri/src/updater.rs`, comandos em `src-tauri/src/commands/mod.rs`)

Estado `UpdaterEstado { fase, versao, notas, progresso, erro, automatico }`,
fases `ocioso | verificando | disponivel | baixando | pronto | erro | atualizado`,
evento `talune://updater-status`. Funções puras testadas com fake:
`estado_inicial`, `progresso_de`, `deve_baixar_automatico(automatico, tocando)`.

- `updater_estado` / `updater_verificar` / `updater_baixar_instalar` /
  `updater_adiar` / `updater_auto_get` / `updater_auto_set`; lista em
  `src-tauri/commands.rs` + `allow-updater-*` na capability, na ordem.
- `verificar_agora`: publica `verificando`; com `TALUNE_FAKE=1` responde
  `atualizado` sem rede; sem update responde `atualizado`; com update guarda
  o `Update` pendente, publica `disponivel` e, se auto ligado e sem
  reprodução (`queue_status_of_pipe`, erro = assume tocando), encadeia o download.
- `baixar_instalar`: usa o pendente ou verifica de novo; publica `baixando`
  com progresso, depois `pronto`. Sem pendente e sem update: `update_unavailable`.
- `adiar`: limpa o pendente e volta a `ocioso`; o próximo ciclo (6 h) oferece de novo.
- Preferência `automatico` (padrão ligado) em `updater.json` no `app_config_dir`,
  restaurada no `setup`; ciclo periódico `30 s → 6 h → …` via `ciclo_periodico`.
- Plugin registrado com `tauri_plugin_updater::Builder::new().build()`;
  config em `tauri.conf.json` (`dialog: false`, endpoint do `talune-app`, `pubkey`);
  `createUpdaterArtifacts: true`. Sem permissão de updater na capability e sem
  toque na CSP: o WebView não chama o plugin (só comandos/evento) e o download
  é HTTP do Rust, fora do `connect-src`.
- Erros: `update_check_failed` / `update_install_failed` (retryable),
  `update_unavailable`; mensagem some do DTO, só `erro` com o código.

### UI (`src/lib/ipc/atualizador.svelte.ts`, Sobre)

- Classe `Atualizador` com deps injetáveis (`ler/verificar/baixar/adiar/definirAuto/assinar`),
  single-flight em `carregar`, `ocupado` contra duplo clique; wrappers
  `updater*` 1:1 em `commands.ts` + `onUpdaterStatus`.
- Sobre ganha o item `sobre.atualizacao` (busca por atualização/update/versão/download/instalar):
  `SettingToggle` do auto, `role="status"` com o texto da fase, `<progress>` no
  download, `Baixar e instalar` + `Depois` quando disponível, `Procurar
  atualizações` nos demais estados. i18n nas três línguas.
- A UI nunca decide: não compara versão, não agenda, não reinicia.

### Release (workflows + `scripts/updater-latest.mjs`)

- Build com `TAURI_SIGNING_PRIVATE_KEY` (+`_PASSWORD`) no env: o Tauri assina e
  gera `.sig` ao lado do artefato.
- `updater-latest.mjs --tag --platform --bundle-dir --version [--notes] [--in] --out`:
  lê o `.sig`, monta `url` do `talune-app`, faz merge da plataforma sobre o
  `latest.json` existente e carimba `pub_date`.
- Windows: sobe MSI + setup.exe + `.nsis.zip` + `.sig`, depois baixa/funde/sobe
  o `latest.json` (`windows-x86_64`). macOS: ganha input `tag` + etapa de anexo
  (DMG + `.app.tar.gz` + `.sig`) e o mesmo merge (`darwin-aarch64`, ou
  `darwin-x86_64` conforme o alvo). Uploads com `--clobber`; sem dispatch.

## Decisão de reprodução (documentada)

Download automático não roda durante reprodução: o shell lê `is_playing` antes
de baixar sozinho e, se tocando (ou se o status falhar), mantém `disponivel`
para o próximo ciclo. O download compete por banda com o streaming e a
instalação é o passo disruptivo; adiar custa no máximo um ciclo. O botão
`Baixar e instalar` é consentimento explícito e ignora a trava. Instalação e
reinício nunca automáticos: no Windows o NSIS passivo reinicia ao instalar
(comportamento do plugin); no macOS o estado `pronto` pede reinício manual.

## Segurança

- Chave privada e senha fora de repos, em `C:\Users\gusmunix\.tauri\` (ACL só
  do dono); pública no `tauri.conf.json`; CI via secrets (só nomes em docs).
- Sem segredo em commit, log, fixture, doc ou DTO; notas do release vêm do
  corpo do release, sem token.
- Dependência nova `tauri-plugin-updater` é MIT/Apache-2.0 (permissiva).

## Testes

- Rust: transições puras + fake (`src-tauri/src/updater.rs`).
- Vitest: `atualizador.test.ts` (store com deps falsas, comandos 1:1, evento);
  `settings.test.ts` (linha do Sobre, deep link, busca); paridade i18n cobre as chaves.

## Pendências / fora do escopo

- Publicar uma 1.1.1 de teste após a próxima release com o updater para validar
  o ciclo ponta a ponta (plano no PR).
- Cask com `auto_updates true` (proposta ao `talune-builds`, outro repo).
- Intel Mac: chave `darwin-x86_64` só gerada se o alvo for pedido; produto é arm64-only (cask).
- Linux/mobile: sem updater (sem engine empacotada / sem canal de bundle).
