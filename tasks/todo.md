# Todo: develop vira main (Talune 0.1)

Canônicos: `labs/TAURI-SVELTE-LABS/PLANO-CLIENT-0.1.md` + `labs/TAURI-SVELTE-LABS/PLANO-DISPATCH.md`.
Um item por entrega mergeada. `[x]` = mergeado em `develop` com gate verde local;
CI da branch passava no merge; regressão de CI posterior vira item novo, não
desmarca o feito.

## Fase 1 — Backend executável

- [x] PR talune-audio#2 — servidor de sessão do pipe (frame, protocolo, server, state, tokio/macros)
- [x] Porta `DomainHandler` + `NullHandler` (audio 1989e0f) — `serve()` recebe handler, fora de `session.*` vai ao root
- [x] Task 1 — `taluned-win` composition root (PR talune-client#5, b12333f): package `engine/` próprio, lock por 1ª instância, loop de aceitação, `ctrl_c` com shutdown
- [x] Task 5 (parte) — root real player (PR talune-client#7, 2ca97f7): TidalResolver + sessão vault, HI_RES 192k pelo caminho novo
- [x] Checkpoint: pipe abre, `status` responde snapshot exato

## Fase 2 — Transporte

- [x] Task 3 — GRAVES do transporte (PR talune-core#24, f19b27c): spawn novo-antes-de-matar, 4 testes de regressão (dreno 0/200 sem fix)
- [x] Task 4 — teste contra `serve()` real (PR talune-core#25, 4858347): `real_serve.rs` (open+snapshot, subscribe com partição, seq 1–5, dreno seq 6–8); dreno de 200 eventos em `named_pipe_client.rs`
- [x] Checkpoint: reconnect com snapshot, zero órfão

## Fase 3 — Auth + contrato

- [x] `probe` DASH (PR talune-core#22, cbc04ba): escolhe parser por `manifest_mime_type`, 3 testes, prova real Hurricane
- [x] Task 5 — defeitos de auth (PR talune-core#23, b2a6487): zumbi derrubada via `lose_session`, mismatch fecha sem rede, `verification_uri` validada; +8 testes, 414→422
- [x] Task 6 — contrato (PR talune-protocol#12, 9f8a84e): 7 structs Q12 com round-trip, seed=0 paliativo, spec seq filtrado, `resolved_tier`/`served_tier`
- [x] Schema fechado (PR talune-protocol#10, eabcd4f): `quality.set` coberto, método sem ramo é recusado
- [x] Checkpoint: gate verde nos 3 repos + `probe` DASH real verde

## Fase 4 — Dispatch completo

- [x] S0+S1 + esqueleto (PR talune-core#20): `status`, `queue.get`, `snapshot()`, portátil provado por grep
- [x] S2+S3 (PR talune-core#26, 7a1b835): 9 transportes + `play`/`queue.set`, 13 suportados
- [x] S4 (parte) shuffle + S5 devices (PR talune-core#27, b11bc16): `shuffle_tracks` migrado para `talune-player`, 15 suportados
- [x] `queue.unshuffle` (PR talune-core#29, 8677b5a): arm + 3 testes. Ressalva: `set_queue` mesmo com fila vazia, decisão do dono pendente
- [x] S6+S9 (PR talune-core#28, 0826a43): catálogo, busca, biblioteca, auth — 33 métodos, exaustivo (38 integração + 14 unit no dispatch)
- [x] Checkpoint: dispatch exaustivo, zero `unsupported_method` fora do escopo

## Fase 5 — Áudio DAC

- [x] Task 14 — container alterno 24 bits no exclusivo (PR talune-audio#5, 2cbe48c): `exclusive_candidates` 24/24↔32/24 + sonda `probe_exclusive_formats`
- [x] Validado no ALC5686: exclusivo 16/44.1 e 24/192 bit-perfect sem chiado (dono, DAC; PRs #12 timing + #13 fome de polling)

## Fase 6 — Shell + release (client)

- [x] Shell fake (PR talune-client#6, 2761f02): 8 comandos, capabilities, CSP limpa
- [x] Shell real (PR talune-client#8, 2c70087): pipe real via `PipeConnector`, fake atrás de `TALUNE_FAKE=1`, live resolve sem erro
- [x] Task 17 — `externalBin` + `tauri build` (PR talune-client#9, 05b4ebc): exe 3,6 MB, MSI 8,64 MiB, NSIS 5,83 MiB, GNU
- [ ] Updater + assinatura + migração settings + deep link (pendente)
- [x] Checkpoint: instalador instala — sidecar dentro provado via `7z l` (MSI/NSIS listam `taluned-win.exe`); falta instalar/rodar/desinstalar com log (dono)

## Fase 7 — UI (Onda 4, NÃO INICIADA — parar aqui antes de codar sem mock escolhido)

- [ ] Task 7: 7 rotas com paridade WinUI, uma fatia por vez
- [ ] Task 8: S6 virtualização medida + mock A/B (dono: abrir HTML no navegador)
- [ ] Checkpoint: login→playback, CSP limpa, escolha registrada

## Fase Mac — paridade primeira classe (bloqueada: sem Mac nesta máquina)

- [x] Task 10: runbook S5 + script coleta (PR talune-audio#6) — execução no Mac pendente do dono
- [x] Task 11: Keychain (PR talune-audio#7) — gate macOS pendente de runner
- [x] Task 12: CI macOS core + check aarch64 (PR talune-core#30, efbc090) — primeiro run real decide
- [x] Task 13: root macOS in-process (PR talune-client#10, c2ad82c) — fiação src-tauri e prova em Mac pendentes
- [x] Checkpoint: Mac toca e passa no gate igual ao Windows (código pronto; prova em hardware + assinatura/notarização pendentes do dono)

## Backlog — decisões do dono

- [ ] S1 MSVC ou GNU por escrito (build hoje é 100% GNU)
- [ ] `DegradeReason` com `#[non_exhaustive]` antes de 1.0?
- [ ] Encerramento gracioso: `SessionCommand::Shutdown` ou observar pipe fechar?
- [ ] `set_queue` com fila vazia no `unshuffle` (guarda como arquivado ou mantém?)
- [ ] Versão e tag da release
- [ ] Task 18: controle remoto / D-pad (spec + media keys desktop; TV real pendente)
- [ ] Task 9 (resto): updater, migração settings, `project-map.json` final
- [ ] CI client: adicionar `TALUNE_REPOS_TOKEN` (mesmo PAT do core) em
  `Velora-Audio/talune-client` — sem ele, checkout dos irmãos falha com
  "Input required and not supplied: token". Comando do dono:
  `gh secret set TALUNE_REPOS_TOKEN --repo Velora-Audio/talune-client`
- [ ] Instalador: instalar MSI/NSIS, abrir o app, desinstalar com log (dono)
- [ ] `docs/TAURI-SVELTE-client-boundary` (branch local do protocol): revisar
  contra ADR 0004 e decidir — merge corrigido, arquivar ou descartar
- [ ] `talune-design`: backlog de fontes/contraste em `docs/status.md:23-41` +
  branch `feat/TAURI-SVELTE-css-export` (commits já em develop? verificar o que
  resta antes de apagar a branch)
- [ ] Teste instável: `the_open_snapshot_precedes_an_event_produced_during_assembly`
  (server.rs) falhou 1x no CI e passou no rerun — observar, quarentenar se repetir

## Fase 8 — Login client (spec tasks/spec-tidal-login.md aprovada; core/protocol prontos)

Regra: portátil no core/protocol/design; client só recebe. Sem `auth-implementation-patterns` no client.

- [x] L1: shell `auth_login` (device + external) + `allow-auth-login` + fake + teste
  - Acceptance: `auth_login({flow})` pede `auth.login` ao engine, devolve `login_id/user_code/verification_uri/expires_in/interval` sem segredo; sem capability não chama
  - Verify: `npm run test`, `cargo test` em `src-tauri`, `npm run lint:css`
  - Files: `src-tauri/commands.rs`, `src-tauri/build.rs`, `src-tauri/capabilities/main.json`, `src-tauri/src/commands/mod.rs`, `src-tauri/src/engine.rs`
- [ ] L2: shell `auth_complete` + `auth_logout` + DTO sem segredo
  - Acceptance: `auth_complete({login_id, callback_url})` pede `auth.complete` e vira logado; `auth_logout()` idempotente; nenhum DTO tem token/device_code/URL assinada
  - Verify: `npm run test`, `cargo test` em `src-tauri`
  - Files: mesmos de L1 + `src-tauri/src/lib.rs`
- [ ] L3: wrappers IPC + tipos + tripwire
  - Acceptance: `commands.ts` expõe `authLogin/authComplete/authLogout/authStatus` tipados sem fork de tipo; `boundary.test.ts` continua varrendo segredos e `{@html}`
  - Verify: `npm run check`, `npm run test`
  - Files: `src/lib/ipc/commands.ts`, `src/lib/ipc/types.ts`, `src/lib/ipc/boundary.test.ts`
- [ ] L4: tela `Auth.svelte` + fiação `ContaNav`
  - Acceptance: exibe `user_code`/`verification_uri` como texto, estados carregando/erro/expirado com prazo, campo ausente desabilita controle; `logada` segue `authStatus()`
  - Verify: `npm run check`, `npm run test`, `npm run build`, `npm run lint:css`
  - Files: `src/routes/Auth.svelte`, `src/App.svelte`, `src/components/nav/ContaNav.svelte`

## Checkpoint: Login client
- [ ] `auth.login → auth.complete → auth.status` logado via shell real + fake
- [ ] `auth.logout` idempotente, sem evento espúrio
- [ ] `npm run check/test/build` + `lint:css` + Cargo `fmt/clippy/test` verdes
- [ ] `docs/status.md` e rota atualizados no client

## Fase 10 — Estabilização da UI e Coleção (pedido do dono 2026-11-08)

Orquestração: Opus só em core/protocol; Svelte com DeepSeek v4.1 Flash; Rust
de shell com GLM 5.3 Flash; revisão/análise com Muse Spark 1.3. Claude só pela
conta Luciana quando necessário. Worktrees em `wt/` (junções para os irmãos).

Regras de orquestração (2026-11-09):
- Integração vai para a branch `release/v1` em cada repo. Nunca merge em
  `develop`; PR só com pedido explícito. Push liberado; hook recusa branch
  fora dos prefixos previstos (`release/v1` é o nome válido para a linha v1).
- Core/protocol com Opus/Claude só quando o dono pedir; default é DeepSeek
  v4.1 Flash (high) para código Svelte e Rust de shell, GLM 5.3 Flash para
  investigação de sistema, Muse Spark 1.3 para análise/specs/revisão.
- Antes de gastar Claude, medir: `claude -p "/usage"` (MLetras) e
  `CLAUDE_CONFIG_DIR=$HOME\.claude-account2 claude -p "/usage"` (Luciana).
- Um commit atômico por item, Conventional Commits em português, autor Gus
  Muniz. Worktrees dos agentes em `wt/`, com junções para os repos irmãos.
- Cliente usa o core por path: o core de trabalho fica em `release/v1`.

Concluído:
- [x] Core: capa de mix/rádio (`dummy-placeholder`) — `afec41d`
- [x] Core: discografia do artista paginável por cursor + fix de corrida na
  preferência de qualidade — `feat/artist-discography-cursor`
- [x] Core: 6 specs de core (artista, review/créditos, recents, coleção extra,
  guest feeds, vídeo/Last.fm/Explore) — `docs/specs-fase-10`
- [x] Protocol: rascunho da wire 1.19 do cache de capas — `docs/spec-cover-cache`
- [x] Client `fix/ui-pequenos`: CacheCapas escondido (R8), título dos feeds
  removido + abas segmentadas, salto ao digitar, espaço = play/pause,
  "Biblioteca" → "Álbuns", filtros com `types` plurais
- [x] Client `fix/shell-encerra-sidecar`: watchdog de 3 s no engine, Job Object
  no shell, shell sobe o filho — música para e o app reabre
- [x] Client `fix/uploads-detalhe`: `album_id` preservado no DTO e no cartão
- [x] Client `feat/barra-origem-da-fila`: `QueueSource` tipado no shell e linha
  de origem na barra

Aberto:
- [ ] Protocol: aprovar wire 1.19 (cache de capas) ou pacote único com as
  propostas das 6 specs
- [ ] Client: decidir busca (Enter vs ao digitar, segurando a altura da lista)

Próximos (contrato já existe, só cliente):
- [x] Coleção via `library.sync`/`library.query`: Álbuns, Artistas seguidos, Faixas, Playlists; WIP honesto para Mixes e rádios, Vídeos, Compras, Salvar para depois, Baixados
- [x] Pesquisa: global vs biblioteca (`scope` do contrato) + filtros como abas com contagem e `?tipo=`
- [x] Fila como sidebar (`fila.html`) + diálogo de limpar fila
- [x] Configurações reorganizadas (`tasks/spec-settings-ia.md`): componentes base, busca, deep link e Áudio › Saída real
- [x] Estados offline e skeletons (`estados.html`); hero continuar no topo do feed (`hero-continuar.html`)
- [x] Trilhos: rolagem horizontal por trackpad; setas nas laterais

Precisa de core/protocol (Opus):
- [ ] Recentes por origem com contagem ("8 músicas ouvidas · Álbum · Artista"), banco local (`talune-core/docs/specs/library.md`)
- [ ] Coleção: Mixes e rádios, Vídeos, Compras, Salvar para depois, Baixados
- [ ] Artista: relacionados, seguir (♥), "ver tudo" em página dedicada com toda a discografia, destaque do lançamento recente, hero com mais imagens (`2026-11-08-media-content.md`)
- [ ] Álbum: texto/review abaixo de ano·faixas·duração; créditos em modal
- [ ] Feeds sem login (`2026-10-31-catalog-guest.md`); feed Uploads tem fonte?
- [ ] Vídeos/clipes; Last.fm (scrobble); Explorar (avaliar ToS de terceiros)
- [ ] Capas animadas da Apple Music (Fase 2): parecer do Muse em
  `talune-core/docs/specs/2026-11-09-videos-lastfm-explore.md` é **não ir**
  (ToS veda e as refs não têm ficha). O seletor só volta depois de spec
  aprovada e do core pronto, nunca antes (R8)
- [x] Sem rota viável: página WIP no cliente (Explorar com rota `/explore` e atalhos reais)

Decisões registradas do dono:
- Cache de capas: o controle visual foi escondido; volta quando a wire 1.19
  existir de verdade (`cover.cache_budget`, uso e limpeza).
- Apple Music: só com implementação no core e ToS resolvido.
- Explorar: próxima grande etapa depois das capas; avaliar ToS antes de expor
  fonte de terceiros ou simplesmente integrar sem aviso, decisão do dono.
- Feeds sem login: for_you/editorial/uploads devem aparecer deslogado como no
  TIDAL; o feed `uploads` tem fonte real (`home/feed/uploads` v2).
- Vídeo: playback não vai para o core (sem HLS/H.264; URL assinada proibida).
- Last.fm: ir com opt-in, chave do usuário, fila local.
- R8 vale para campo de contrato simulado. Preferência local de aparência
  (transparência/Mica, modo do tocador) é do cliente e fica visível; a
  reorganização de Configurações removeu as duas por engano (`fix/settings-aparencia`).
- Wire 1.19 aprovada como pacote único (2026-11-09): cache de capas +
  propostas das 6 specs do core. Capas só em qualidade máxima (estática e
  animada): `cover.quality` depreciada na 1.19 (get devolve `maximum`, set
  aceita os valores antigos e devolve `maximum`), remoção na 2.0; a UI só
  mostra ligar/desligar capas animadas.

## Fase 9 — Profile do usuário (spec tasks/spec-auth-profile.md aprovada; fluxo auth intocado, só adição MINOR 1.14)

Regra: portátil no core/protocol; client só recebe. Sem copiar `labs/refs`. Fixtures fictícios.

- [x] P1: contrato-profile (`talune-protocol`, MINOR 1.13→1.14)
  - Acceptance: `UserProfile` tudo-opcional + `AuthState.profile?`; `PROTOCOL_MINOR=14`; schema com `$defs/userProfile`; fixtures `auth.status/complete/changed.logged_in` com "Ouvinte Silva"; nenhum teste existente quebra; tag só pelo dono
  - Verify: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
  - Files: `src/lib.rs`, `schema/v1/message.schema.json`, `fixtures/responses/auth.status.json`, `fixtures/responses/auth.complete.json`, `fixtures/events/auth.changed.logged_in.json`, `docs/specs/<data>-auth-user-profile.md`, `docs/methods.md`, `docs/versioning.md`, `docs/status.md`, `docs/README.md`, `CHANGELOG.md`, `Cargo.toml`
- [ ] P2: nucleo-profile (`talune-core`)
  - Acceptance: `GET users/me` com mock (completo/parcial/vazio); `LoginManager` guarda/limpa profile com sessão/logout; refresh mantém; `state_of()` propaga `profile`; `display_name` = nome ou username
  - Verify: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
  - Files: `crates/talune-api/src/user.rs` (novo) ou `v2.rs`, `crates/talune-api/src/auth/manager.rs`, `crates/talune-engine-dispatch/src/auth.rs`
- [ ] P3: shell-profile (`talune-client` src-tauri)
  - Acceptance: `AuthStatus.profile` real do engine (hoje `None`); DTO sem token/device_code/URL; cliente com minor < 14 trata ausente sem quebrar
  - Verify: `npm run test`, `cargo test` em `src-tauri`
  - Files: `src-tauri/src/commands/mod.rs`, `src-tauri/src/engine.rs`
- [ ] P4: tela-profile (`talune-client` src)
  - Acceptance: logada some Entrar e mostra avatar com inicial + nome; deslogada inverso; sem nome desabilita em vez de inferir; email nunca renderizado; `boundary.test.ts` estendido
  - Verify: `npm run check`, `npm run test`, `npm run build`, `npm run lint:css`
  - Files: `src/components/nav/ContaNav.svelte`, `src/lib/ipc/types.ts`, `src/lib/ipc/commands.ts`, `src/lib/ipc/boundary.test.ts`

## Checkpoint: Profile
- [ ] `auth.status` logado traz profile; logout limpa; cliente antigo ignora campo novo
- [ ] ContaNav exibe nome/inicial; Entrar some logada
- [ ] Gate verde nos três repos + `lint:css`; `docs/status.md` atualizados
