# Changelog — workspace

## [Unreleased]

### Added

- ADR 0006 (aceito): fusão dos cinco repos de produto em monorepo com a
  meta-raiz como base; histórico preservado por `git filter-repo` com tag
  prefixada por repo; uma versão de produto, um CHANGELOG e uma tag; trunk-based
  com CI em PR; `talune-app` fora, como canal público do updater. Spec da
  migração e script de execução em `docs/specs/2026-11-26-fusao-monorepo.md` e
  `scripts/consolidate-monorepo.sh`.
- Skill `talune-release-and-versioning` na raiz, com o fluxo de branch, versão,
  pipeline e release dos cinco repos.
- 1.0.0 do produto: protocolo crate 1.0.0 com wire 1.23 e tag `v1.23.0`; core,
  áudio e cliente em 1.0.0.

### Changed

- Workspace Cargo único na raiz: membros de `protocol`, `core`, `audio` e
  `client`, um `Cargo.lock`, toolchain e `[profile.release]` compartilhados.
  Build de release continua por pacote (`cargo build --release -p <crate>`),
  nunca `--workspace`.
- CI e release consolidados na raiz: `ci.yml` em PR/push e `release.yml` por
  tag `v*`, sem checkout de repos irmãos e sem `TALUNE_REPOS_TOKEN`; publicação
  no `talune-app` com `TALUNE_RELEASE_TOKEN` e `latest.json` no job `manifest`.
- Correção: release do `talune-client` habilita a feature
  `custom-protocol`; sem ela o Tauri embutia `devUrl` e mostrava
  `Could not connect to localhost:1420`.
- Fase 7.4 Linux: shell Tauri conecta no `UnixConnector`, spawna o
  `taluned-win` irmão e encaminha eventos; root e cofre já ativos.
- Fase 7.2 IPC: servidor de sessão extraído para `talune-audio-session`
  (portátil) e `UnixConnector` no `talune-engine-pipe` em
  `$XDG_RUNTIME_DIR/talune-<uid>.sock`.
- Fase 7.1 Linux: `talune-audio-linux` com ALSA `default` via
  PipeWire/WirePlumber no compartilhado e `hw` no exclusivo/bit-perfect;
  fallback, descoberta de placas e teste de fumaça do default.
- Enforcement de camada no workspace: `deny.toml` com licenças/bans,
  `scripts/check-layers.py` e teste R5 em `client/src-tauri/src/r5.rs`.
- Docs da fusão: README/AGENTS/CONTRIBUTING do monorepo, docs de área
  alinhados, CHANGELOGs antigos em `docs/archive/changelogs/` e uma única
  biblioteca de skills na raiz.
- `project-map.json` ganha a capability `collection_feed` (wire 1.22):
  normalização de `v2/feed/activities` no `talune-api`, despacho no
  `talune-engine-dispatch` e desenho da rota `/feed` no shell, sem catálogo no
  Feed.
- `project-map.json` ganha a capability `catalog_explore_ui` (shell e rota
  `/explore` sobre `catalog.explore`); `GOALS.md` troca a pendência única de
  Explorar pelos itens que dependem de incremento de contrato (pílulas de
  gênero, humor e década, seção de HiRes/Masters e "Ver tudo" por seção).
- Stack do cliente passa a ser Svelte 5 com Vite e Tauri 2; `talune-platform` e
  `talune-client` entram no mapa como repos planejados.
- `talune-windows`, `talune-apple` e `talune-android` entram em arquivamento
  depois da extração.
- Skills de CI e de refinamento saem da raiz; entram `svelte` e
  `tauri-development`.
- Pipeline de CI só em `push` na `main`; `develop`, `staging`, `release`,
  `hotfix` e PR não disparam CI. `branch-name.yml` sai dos repos de produto.
  O release macOS só roda por `workflow_dispatch` na `main`; tag não dispara
  build.

## [0.1.0] - 2026-10-27

### Added

- Repo meta com `AGENTS.md`, `README.md` e `.editorconfig`.
- Biblioteca ampla de skills em `.agents/skills` com `skills-lock.json`.
- Seis repos de produto e um laboratório privado.
