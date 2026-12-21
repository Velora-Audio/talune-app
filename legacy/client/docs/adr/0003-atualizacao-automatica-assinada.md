# ADR 0003 — Atualização automática assinada via `tauri-plugin-updater`

Status: proposto em 2026-11-14.

Complementa o ADR 0001 do cliente (`0001-shell-and-router.md`) e responde à
pendência "assinatura, updater e deep link" de `docs/route.md` §3. Decisão
medida contra o `tauri-plugin-updater` 2.14.1 (docs.rs) e o `tauri` 2.12.4 do
`src-tauri/Cargo.toml`.

## Contexto

A atualização hoje é manual: o dono anexa MSI/NSIS no `talune-app` e o cask
aponta o DMG. Sem canal de update no app, cada release exige ação do usuário
fora do cliente. O endpoint canônico passa a ser
`https://github.com/Velora-Audio/talune-app/releases/latest/download/latest.json`.

## Verificação do plugin (docs.rs, 2.14.1)

| Item | Evidência |
| --- | --- |
| Licença | MIT OR Apache-2.0 (página docs.rs do crate) |
| Checagem | `UpdaterExt::updater()` + `Updater::check()` devolve `Option<Update>` |
| Download | `Update::download(on_chunk, on_finish)` devolve bytes; `Update::install(&bytes)` verifica e instala |
| Assinatura | minisign: `pubkey` no `tauri.conf.json`, `.sig` ao lado do artefato, verificação antes de instalar |
| Alvos | `windows-x86_64[-nsis|-msi]` (passivo, sai e relança) e `darwin-aarch64`/`darwin-x86_64` (`.app.tar.gz` universal, relançar manual) |
| Config | `plugins.updater { active, dialog: false, endpoints, pubkey, windows.installMode: passive }` + `bundle { createUpdaterArtifacts: true, windows.nsis.installMode: currentUser }` |

## Decisão

1. Checagem conduzida pelo shell Rust: atraso de 30 s no arranque e a cada
   6 h, mais ação manual "Procurar atualizações" em Configurações → Sobre.
2. `plugin-os` continua recusado: a plataforma já vem de `client_info`
   (spec `2026-11-06-janela-personalizada.md`); o updater não cria segunda
   fonte de verdade nem permissão nova de SO.
3. Download automático só com "Atualizar automaticamente" ligado (padrão) e
   sem reprodução em curso; o modo automático só baixa (guarda os bytes,
   estado `pronto`) e nunca instala nem reinicia. Instalar exige o botão
   "Instalar e reiniciar" e, no macOS, relançar exige o botão "Reiniciar
   agora". Download manual ignora a trava (consentimento explícito).
4. A UI só exibe o estado (`ocioso`, `verificando`, `disponivel {versao,
   notas}`, `baixando {progresso}`, `pronto`, `reiniciar`, `erro`,
   `atualizado`) e envia intenções (`updater_verificar`,
   `updater_baixar_instalar`, `updater_instalar`, `updater_reiniciar`,
   `updater_adiar`, `updater_auto_get/set`) por comando/evento `talune://updater-status`.
5. Chave minisign fora de qualquer repo: privada e senha em
   `C:\Users\gusmunix\.tauri\` (ACL só do dono), pública no
   `tauri.conf.json`, par de secrets `TAURI_SIGNING_PRIVATE_KEY*` no
   `talune-client` para o CI assinar.
6. `latest.json` no formato Tauri v2 (`version`, `notes`, `pub_date`,
   `platforms.<alvo> { url, signature }`) sobe para o release do
   `talune-app`: cada workflow (Windows/macOS) sobe só o fragmento da
   própria plataforma (`scripts/updater-latest.mjs` + `--clobber` no próprio
   arquivo) e `updater-manifest.yml` funde os fragmentos em `latest.json`
   do zero (`scripts/updater-manifest.mjs` + `--clobber`), sem merge
   incremental e sem corrida.
7. Instalado via Homebrew: recomendar `auto_updates true` no cask (mudança
   no `Velora-Audio/talune-app`, fora deste repo, só quando a primeira
   versão com updater for publicada).

## Alternativas consideradas

- `dialog: true` do plugin: mostra diálogo nativo fora do design e fora do
  i18n pt-BR/en/es; rejeitado, a UI própria já cobre.
- Download automático durante reprodução: rejeitado; o download compete por
  banda com o streaming — adiar o download até a pausa custa no máximo um
  ciclo de 6 h.
- Instalação automática após o download: rejeitada; instalar encerra o app
  no Windows e troca arquivos sob o usuário — exige o botão "Instalar e
  reiniciar". Reinício automático no macOS: rejeitado; exige o botão
  "Reiniciar agora".

## Consequências

- `tauri-plugin-updater = "2"` no shell; sem dependência nova no frontend
  (só comandos/evento) e sem permissão de updater na capability (o WebView
  não toca no plugin; a CSP não muda).
- Workflows passam os secrets de assinatura no build e publicam `.sig` +
  fragmentos (`latest-windows.json`, `latest-darwin.json`); `updater-manifest.yml`
  funde em `latest.json`; sem secret, o build local gera artefato sem assinatura e o
  updater o recusa.
- Perder a chave privada inviabiliza updates assinados futuros: backup da
  chave e da senha com o dono.
