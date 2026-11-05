# Todo: develop vira main

## [x] Task 1: `taluned-win` composition root (PR talune-client#5, b12333f)
**Description:** Criar binário `taluned-win` como package próprio no `talune-client`, ligando `Dispatcher` ao `serve()` do sidecar, com lock por `FILE_FLAG_FIRST_PIPE_INSTANCE`.
**Acceptance criteria:**
- [ ] `taluned-win.exe` existe em `target/release`
- [ ] Pipe `talune-<SID>` abre e `daemon status` responde
**Verification:**
- [ ] Tests pass: `cargo test -p talune-windows-engine` (ou package novo)
- [ ] Build succeeds: `cargo build --release`
- [ ] Manual check: `daemon status` via `TALUNE_PIPE` retorna `Stopped`
**Dependencies:** None
**Files likely touched:**
- `talune-client/engine/` (package próprio `taluned-win`, sem `tauri-build`)
**Estimated scope:** M (3-5 files)

## [x] Task 2: Porta `DomainHandler` no sidecar (talune-audio 1989e0f)
**Description:** Expor porta de domínio no servidor de sessão do `talune-audio` para o root implementar sobre o dispatch, sem vazar tipo de core.
**Acceptance criteria:**
- [ ] `status` via pipe retorna `Snapshot.status` exato, sem `unsupported_method`
- [ ] `ping`/`session.*` continuam funcionando
**Verification:**
- [ ] Tests pass: `cargo test -p talune-audio-sidecar`
- [ ] Build succeeds: `cargo build --release`
**Dependencies:** Task 1
**Files likely touched:**
- `talune-audio/windows/sidecar/src/session/server.rs`
**Estimated scope:** S (1-2 files)

## Checkpoint: Backend executável
- [x] Pipe abre, `status` responde snapshot exato
- [x] `cargo fmt`, `clippy`, `test`, `build --release` verdes

## [x] Task 3: GRAVES do transporte (PR talune-core#24, f19b27c)
**Description:** Corrigir `open` surdo, `subscribe` surdo, supervisor órfão e `close` sem dreno no `talune-engine-pipe`.
**Acceptance criteria:**
- [ ] Timeout nunca anuncia `Online` sem snapshot
- [ ] 100 reconnects deixam 1 filho rastreado
- [ ] 200/200 eventos drenados no close
**Verification:**
- [ ] Tests pass: `cargo test -p talune-engine-pipe`
**Dependencies:** Task 2
**Files likely touched:**
- `talune-core/crates/talune-engine-pipe/src/client.rs`
- `talune-core/crates/talune-engine-pipe/src/supervisor.rs`
**Estimated scope:** M

## [x] Task 4: Fake substituído por teste real (PR talune-core#25, 4858347)
**Description:** Trocar teste contra `FakeDaemon` por cliente contra `serve()` real via duplex.
**Acceptance criteria:**
- [ ] Teste cliente×servidor real verde, sem fake no caminho
**Verification:**
- [ ] Tests pass: `cargo test -p talune-engine-pipe`
**Dependencies:** Task 3
**Estimated scope:** S

## Checkpoint: Transporte
- [x] 10k requests sem perda, reconnect com snapshot

## [x] Task 5: Defeitos de auth (PR talune-core#23, b2a6487)
**Description:** Sessão zumbi, `client_id` do grant, validação de `verification_uri`.
**Acceptance criteria:**
- [ ] Refresh falho derruba para `LoggedOut` com teste
- [ ] Mismatch de client falha fechado
- [ ] Fixture + teste negativo de URI verdes
**Verification:**
- [ ] Tests pass: `cargo test -p talune-api`
**Dependencies:** None (paralelizável com Task 1-2)
**Files likely touched:**
- `talune-core/crates/talune-api/src/auth.rs`
- `talune-core/crates/talune-api/src/auth/device.rs`
**Estimated scope:** M

## [x] Task 6: Contrato Q12 + Q2 + `seq` + `quality_tier` (PR talune-protocol#12, 9f8a84e)
**Description:** Tipos de params dos 7 métodos, seed `random`, spec de `seq` filtrado, texto de `quality_tier`.
**Acceptance criteria:**
- [ ] Params fazem round-trip, `random` com seed documentada
- [ ] Spec bate com `server.rs:717`
**Verification:**
- [ ] Tests pass: `cargo test -p talune-protocol`
**Dependencies:** Task 5
**Estimated scope:** M

## Checkpoint: Núcleo
- [x] Gate verde nos 3 repos + `probe` DASH real verde (PR talune-core#22, cbc04ba)
- [x] Dispatch S2+S3 (PR talune-core#26, 7a1b835): 11 métodos, 13 suportados
- [x] Dispatch S4+S5 (PR talune-core#27, b11bc16): shuffle + devices.list, 15 suportados
- [x] Dispatch S6-S9 (PR talune-core#28, 0826a43): catalogo, busca, biblioteca, auth — 32 métodos, exaustivo
- [x] Root real player (PR talune-client#7, 2ca97f7): TidalResolver + sessão vault, HI_RES 192k pelo caminho novo

## Task 7: Comandos Tauri + 7 rotas
[x] Shell fake (PR talune-client#6, 2761f02)
[ ] 7 rotas com paridade UI (Onda 4)
**Description:** Comandos por domínio com DTO fechado, eventos `engine://`, rotas com paridade contra WinUI.
**Acceptance criteria:**
- [ ] Login→playback funciona contra fake, grep de segredo limpo
- [ ] CSP sem wildcard/inline
**Verification:**
- [ ] Tests pass: `npm run check`, `npm run test`, `cargo test`
**Dependencies:** Tasks 1-6
**Estimated scope:** L (fatiar por rota se crescer)

## Task 8: S6 + mocks com dono
**Description:** Fixar limiar de virtualização com números reais e escolher mock A/B com o dono.
**Acceptance criteria:**
- [ ] Limiar registrado a partir de HTML aberto em navegador real
- [ ] Mock escolhido e layout TV vira spec
**Verification:**
- [ ] Manual check: dono abre `SPIKE-S6/` + `UI-MOCKS/`
**Dependencies:** Task 7
**Estimated scope:** S

## Checkpoint: Cliente
- [ ] Fluxo login→playback, CSP limpa, escolha registrada

## [x] Task 14: Exclusivo 24/192 no DAC USB (ALC5686) (PR talune-audio#5, 2cbe48c)

## [x] Task 15: `queue.unshuffle` no wire (resto do S4) (PR talune-core#29, 8677b5a)
**Description:** Arm `queue.unshuffle` no dispatch com os testes portados restantes.
**Acceptance criteria:**
- [ ] `unshuffle` responde e exaustividade continua verde
**Verification:**
- [ ] Tests pass: `cargo test -p talune-engine-dispatch`
**Dependencies:** S4+S5
**Estimated scope:** XS

## [x] Task 16: Comandos Tauri reais no pipe + eventos `engine://` (PR talune-client#8, 2c70087)
**Description:** `src-tauri` consome o pipe do sidecar (resolve real via dispatch S0-S9); fake vira fallback de dev. Eventos `engine://` do player.
**Acceptance criteria:**
- [ ] Comando real resolve faixa (sem áudio audível na sessão 0, resolve sem erro)
- [ ] boundary.test.ts verde, CSP limpa
**Verification:**
- [ ] Tests pass: `npm run check`, `npm run test`, `cargo test`
**Dependencies:** Root real player
**Estimated scope:** M

## [x] Task 17: `externalBin` + `tauri build` (GNU; MSVC pendente do dono) (PR talune-client#9, 05b4ebc)
**Description:** Empacotar sidecar via `externalBin`, rodar `tauri build` e registrar o que falta (S1).
**Acceptance criteria:**
- [ ] `tauri build` passa ou falha documentada item a item
**Verification:**
- [ ] Manual check: instalador/bundle gerado ou lista de bloqueio
**Dependencies:** Task 16
**Estimated scope:** M

## Task 18: Controle remoto / D-pad (TV + media keys desktop)
**Description:** S8 TV: foco espacial do zero em HTML (roving tabindex, BACK em camadas, seek global, restoreFocusToken, overscan). Desktop: media keys via shell. Spec primeiro, sem TV real aqui — matriz de paridade contra Qobuz TV.
**Acceptance criteria:**
- [ ] Spec de foco espacial escrita; shell expõe media keys
- [ ] Sem TV real: marcado como pendente de validação no aparelho
**Verification:**
- [ ] Tests pass: gate do client verde
- [ ] Manual check: dono valida em TV real (bloqueado até lá)
**Dependencies:** Task 7 rotas
**Estimated scope:** L (fatiar: spec, shell keys, UI foco)
**Description:** Negociar formato exclusivo 24/192 no DAC USB (PCM 24/192 declarado). Hoje `win.rs` recebe `Could not find a compatible format` e cai para shared declarado (correto, mas não bit-perfect).
**Acceptance criteria:**
- [ ] Exclusivo 24/192 abre com `bit_perfect: true`, ou lista de formatos do driver registrada provando limite do aparelho
- [ ] Fallback shared continua declarado se negar
**Verification:**
- [ ] Tests pass: `cargo test -p talune-audio-sidecar`
- [ ] Manual check: DAC USB, `daemon status` com `mode` e `fallback_reason`
**Dependencies:** Task 4
**Estimated scope:** S

## Task 9: Release
**Description:** `tauri build` com bundler, migração settings, docs e `project-map.json`.
**Acceptance criteria:**
- [ ] Instalador instala limpo, gate 5 repos verde
**Verification:**
- [ ] Tests pass: CI dos 5 repos
- [ ] Manual check: instalador em Windows limpo
**Dependencies:** Tasks 1-8
**Estimated scope:** M

## Fase Mac — paridade primeira classe (PLANO-CLIENT-0.1 §2: macOS 13+ no 0.1, logo após Windows)

## Task 10: CoreAudio 10 min + troca de device + hog em macOS real (S5)
**Description:** Validar em macOS 13+ real: 10 min in-process com WebView ocupado, troca de device sem reiniciar UI, hog/exclusive com fallback declarado.
**Acceptance criteria:**
- [ ] 10 min contínuos sem underrun, troca de device sem restart
- [ ] Exclusivo recusado cai para shared declarado
**Verification:**
- [ ] Manual check: macOS 13+ real, log de posição contínuo
**Dependencies:** Task 4
**Estimated scope:** M

## Task 11: Cofre Keychain no macOS (paridade DPAPI)
**Description:** SecretStore nativo Keychain injetado no init, mesma opacidade do cofre DPAPI (sem Debug/leitura fora da thread).
**Acceptance criteria:**
- [ ] Auth real no macOS com sessão persistida, sem segredo em log
**Verification:**
- [ ] Tests pass: cofre + auth no mac
**Dependencies:** Task 10
**Estimated scope:** M

## Task 12: CI macOS + targets Apple + assinatura
**Description:** Job macos-latest no core e no client, `cargo check` aarch64-apple-darwin + x86_64-apple-darwin (gap E0463), pipeline assinatura/notarização.
**Acceptance criteria:**
- [ ] CI verde no mac, `.dmg` assinado instala
**Verification:**
- [ ] Tests pass: CI dos 5 repos incluindo mac
**Dependencies:** Task 10
**Estimated scope:** M

## Task 13: Root macOS in-process (sem daemon)
**Description:** Composition root macOS no processo do shell Tauri (sem named pipe, sem `taluned-win`), plugin com ciclo de vida + Now Playing futuro.
**Acceptance criteria:**
- [ ] `play` resolve e toca no mac sem processo separado
**Verification:**
- [ ] Tests pass: engine + shell no mac
- [ ] Manual check: macOS real com saída CoreAudio
**Dependencies:** Tasks 10-11
**Estimated scope:** L
