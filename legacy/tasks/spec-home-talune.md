# Spec: Home do Talune (logado/deslogado + abas + Explorar + Feed)

## Capability Map

| Module id | Responsabilidade | Depende de |
|---|---|---|
| contrato-home | `catalog.home` + `feed?`, capability `catalog.feeds`, `layout compact`, kind `recently_played`, badges no item | — |
| nucleo-home | Feed v2 logado + fallback v1, guest v1/convite; normalizador por item; `catalog.more` com cursor v2 | contrato-home |
| shell-home | `catalog_home` 1:1 (com `feed`), DTO sem segredo/URL assinada, capability | nucleo-home |
| tela-home | `Home.svelte`: abas For you/Editorial/Uploads, hero, trilhos, convite; `/feed` temporal; `/explore` hierárquico | shell-home |

Build order: contrato-home → nucleo-home → shell-home → tela-home (fatiar: 1) abas+badge na Home, 2) Explorar, 3) Feed)

## Objective

Home no padrão tidalfast com nossos componentes: abas por feed, hero continuar,
trilhos com ver-tudo, convite deslogado honesto. Explorar hierárquico e Feed
temporal como rotas próprias (não placeholders). Sucesso: cada aba pinta do
seu feed, badge só de campo, `requires_session` vira convite, Feed agrupa por
recência com não-lido, Explorar navega por níveis.

## Assumptions

1. Feed v2: `GET {api}/v2/home/feed/{static,editorial,uploads}` + `deviceType`,
   `platform`, `locale`, `timeOffset`, `limit` (conta MÓDULOS), `cursor`;
   header `x-tidal-client-version` obrigatório.
2. Guest: `client_credentials` SEM segredo foi recusado (`Invalid client
   credentials`) — deslogado = convite, sem vitrine inventada, até D2 decidir
   por credencial de serviço.
3. `limit` do contrato é por SEÇÃO; nunca repassar ao feed (página de módulos
   fixa em 50 no core).
4. Dedupe POR SEÇÃO (o TIDAL repete item entre trilhos); teto 12→24.
5. `feed` desconhecido = `invalid_request` (não fallback silencioso).
6. `labs/refs` é só leitura; nada entra como cópia.

## Tech Stack

- Protocolo: Rust, JSON Schema em `schema/v1`, fixtures em `fixtures/`.
- Core: `talune-api::Catalog` (feed v2 + fallback v1), `talune-engine-dispatch`
  (`catalog.home`), `SecretStore` injetado.
- Shell: Tauri 2, comandos em `src-tauri/src/commands/mod.rs`, lista em
  `src-tauri/commands.rs`, `allow-*` em `capabilities/main.json`.
- Tela: Svelte 5 runes, `svelte-spa-router`, CSS com tokens `talune-design`.

## Commands

```powershell
# protocol / core
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test

# client
npm ci
npm run check
npm run test
npm run build
npm run lint:css
cd src-tauri
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

## Project Structure

```
talune-protocol/
  src/lib.rs              CatalogHomeParams.feed?, catalog.feeds, layout compact, kind recently_played, badges?
  schema/v1/              CatalogPage com feed/layout/badges
  fixtures/               catalog.home.{static,editorial}.json (+ uploads quando houver fixture real)
talune-core/
  crates/talune-api/src/catalog.rs        feed v2 + fallback v1, normalizador por item
  crates/talune-engine-dispatch/src/catalog.rs  dispatch catalog.home/more
talune-client/
  src-tauri/src/commands/mod.rs|engine.rs  catalog_home (+feed) + DTO sem segredo
  src/lib/ipc/commands.ts|types.ts         catalogHome({feed?}) tipado
  src/routes/Home.svelte                   abas + hero + trilhos + convite
  src/routes/Feed.svelte                   temporal com seen (fatia 3)
  src/routes/Explorar.svelte (nova)        hierárquica por níveis (fatia 2)
```

## Code Style

Rust: erro tipado, sem `unwrap()`/`panic!` em produção, sem comentário novo.
Svelte: `<style>` scoped, classe em português, valor visual só de token ou
`color-mix()`, `onclick`, `{#snippet}`, `class` array/objeto.

## Testing Strategy

- Protocolo: fixtures por feed; `every_method...` continua verde (sem método
  novo sem fixture); `invalid_request` pra feed desconhecido.
- Core: v2→seções, `COMPACT_GRID_CARD→compact`, `SHORTCUT_LIST→shortcut`,
  contexto composto no título, view-all→cursor, fallback v1, guest/convite,
  dedupe por seção.
- Cliente: `vitest` abas/hero/trilhos/convite/feed-temporal/explore-níveis;
  `boundary.test.ts` sem segredo/URL assinada/`{@html}`; `svelte-check`,
  `lint:css`.

## Boundaries

- Always: spec antes de código; DTO sem segredo/URL assinada; `requires_session`
  vira convite; campo ausente omite (nunca simula); badge SÓ de campo do
  contrato; atualizar `docs/status.md` + `CHANGELOG.md`.
- Ask first: D2 credencial de serviço pro guest; selo além de `quality`;
  `MAGAZINE`/promo; `Presse `vibes` dinâmico; N+1 de pendentes no pipe.
- Never: fork local de tipo; inferir item/seção/data; URL assinada no WebView;
  copiar código das refs; `catalog.explore` sem fixture/fake; `PlaySource`
  nesta fatia; commit segredo; GPL/AGPL; comentário novo; push em `main`;
  `--no-verify`.

## Success Criteria

- [ ] `catalog.home {feed: for_you|editorial|uploads}`: cada aba do seu feed;
  desconhecido = `invalid_request`.
- [ ] `COMPACT_GRID_CARD→compact`, `SHORTCUT_LIST→shortcut`, título com
  contexto composto, `viewAll→next_cursor` (fim em página curta).
- [ ] Logado: hero + trilhos por aba; deslogado: convite honesto (sem vitrine
  inventada até D2).
- [ ] `catalog_home` 1:1 + capability + fake por feed; `catalogHome({feed?})`.
- [ ] Home: abas For you/Editorial/Uploads (ocultável), hero, trilhos com
  ver-tudo SÓ com `next_cursor`, badge só de campo.
- [ ] Explorar (fatia 2): raiz pills→página→ver-tudo, servidor-driven.
- [ ] Feed (fatia 3): temporal Este mês/Passado/Antigos, `seen` + mark-seen.
- [ ] Gate verde nos três repos + `lint:css`.

## Estado atual (evidência)

- Protocolo tem `catalog.home` SEM `feed` (v1.6); `COMPACT_GRID_CARD` cai em
  `unknown`+grid; sem badges; `every_method...` trava método sem fixture.
- Core atende v1 (`pages/home`, `for_you`, `my_collection_my_mixes`), dedupe
  global, teto 12; sem feed v2, sem roteamento por aba.
- Shell tem `catalog_search`/`library_list` com `TrackSummary` sem seção; SEM
  `catalog_home` no wire (só fake local na branch).
- Home pinta `CatalogPage` genérica; sem abas, sem badge, sem compact.
- Refs: tidalfast (MIT) como padrão de feed/abas/badges/promo; sonora (temporal
  semanal); phonia sem home; mocks D+merged sem Explorar/Feed desenhados.

## Open Questions

1. D2: credencial de serviço pro guest (medir `client_credentials`), ou convite
   permanente?
2. Uploads oculta por ajuste (como tidalfast) ou sempre visível?
3. `MAGAZINE`/selo além de `quality`: adiar ou modelar (`wide_image`, `badges[]`)?
4. `vibes` dinâmico ou rótulo local fixo?
5. Feed temporal: janela mensal (tidalfast) ou semanal (sonora)?
