# Changelog

Todas as mudanças relevantes deste repositório.

Formato: [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/).
Versionamento: [SemVer](https://semver.org/lang/pt-BR/).

## [Unreleased]

### Added

- Planejado (sem implementação): truncamento de sidebar e player bar
  (ellipsis + tooltip + largura mínima). Spec em
  `docs/specs/2026-11-01-truncation.md`.
- Referência de estudo em `docs/reference/tidalfast-blueprint/` (01–11, 13,
  TELAS-1/2/3 com README próprio): informa, não normatiza.
- Componentes `sidebar-item`, `collection-menu`, `playlist-row`,
  `home-tabs`, `explore-section`, `entity-header`, `player-bar` e
  `overlay`; `lyrics-panel`, `credits-panel`, `queue`, `equalizer` e
  `visualizer` atualizados com o estudo; índice e medidas em
  `docs/kit/components.md`.
- Layout desktop com rail (Música, Explorar, Feed, Upload, Coleção com
  9 itens e “Todas as playlists”), home com 3 abas, Explore, biblioteca
  de 10 abas, player bar 88, fila 334/r12 (estudo) e now playing de
  3 abas com letras sincronizadas.
- Tokens aditivos `size.sidebarRow`, `size.compactCard`,
  `size.exploreChip`, `size.playerAction`, `size.nowPlayingCover`;
  `meta.version` 3; galeria regenerada.
- Contrato de port com Explore, biblioteca de 10 abas, fila com abas e
  estados `WIP`; divergência fila 334 vs `size.queuePanel` 360 em
  `docs/kit/decisions.md`.

### Changed

- Cores de qualidade alinhadas à spec oficial do TIDAL
  (`labs/UI-Official/screens/now-playing.md`, seção **Qualidade exibida**):
  `qualityHiRes` passa de `#33FFEE` para `#FFD432` (mesmo tier de MAX) e
  `qualityLow` passa de `#787887` para `#E4E4E7`. Documentação de cor, kit,
  badge, ícones, status e galeria regenerada. Windows espelha no build
  `develop-48333b4`; Apple e Android usam os mesmos tokens.
- Specs de UI/UX, status, rota e README refletem o estudo, o estado
  `WIP` e a regra “design vence refs; Geist/Geist Mono”.

### Removed

- Diretório `docs/reference/tidalfast-blueprint/` (18 arquivos) e as
  referências a ele. O design do Talune é fonte própria e não mantém
  blueprint de UI de terceiro no repositório de produto.

### Added

- Kit de design em `docs/kit/`: foundations, tipografia, adapt, layout
  desktop, 11 componentes, patterns, decisões e contrato de port
  Windows/macOS.
- Tokens aditivos: grupo `size`, `color.nowPlayingTint`,
  `color.lyricsInactive`, `type.weightDemi`, `type.sizeMicro` e
  `meta.version 0.2.0`; overrides em `tokens/platform/`.
- Validador (`generators/validate.py`), geradores XAML/Swift/Kotlin
  (`generators/gen_tokens.py`) e preview (`generators/preview/build.py`).

## [0.1.0] - 2026-10-27

### Added

- Tokens, paleta, tipografia, movimento e specs de UI/UX.
- Medidas da página iguais às do TIDAL/TidalFast (decisão de produto em
  2026-11-07): `size.contentMax` passa de 1440 para 1500 (o kit já pedia
  coluna de 1500 em `docs/kit/layout-desktop.md`) e `size.queuePanel`
  passa de 360 para 350 (`--playQueueWidth` do TIDAL e
  `QUEUE_WRAPPER_WIDTH` do TidalFast). Kit, divergências, galeria e
  artefatos regenerados.
