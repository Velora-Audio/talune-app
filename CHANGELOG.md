# Changelog — workspace

## [Unreleased]

### Changed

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

## [0.1.0] - 2026-10-27

### Added

- Repo meta com `AGENTS.md`, `README.md` e `.editorconfig`.
- Biblioteca ampla de skills em `.agents/skills` com `skills-lock.json`.
- Seis repos de produto e um laboratório privado.
