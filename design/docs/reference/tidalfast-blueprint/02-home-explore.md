# Home e Explore — tidalfast canônico

## 02.1 Home — objetivo

Página de entrada logada: atalhos, prateleiras do feed, tocadas recentes, top artistas/faixas e recomendações.

- Rota: `Page::Home` (`"home"`). Fonte: `src/model.rs:171`.
- Entrada: `home::show`. Coluna limitada a 1500 (1540 com padding) e 92% da janela menos sidebar, 40 entre blocos. Fonte: `src/ui/home.rs:40`.
- Offline mostra título/sugestão de `downloads::offline_*`, sem feed. Fonte: `src/ui/home.rs:18`.

## Anatomia

1. Abas do feed: For you / Staff Picks / Uploads.
2. Atalhos (quick access): grade de 3 colunas vinda de `SHORTCUT_LIST` ou 6 playlists recentes como fallback; nada desenhado enquanto carrega. Fonte: `src/ui/home.rs:145`.
3. Prateleiras TIDAL (`tidal_shelves`) quando `home.made_for_you` visível.
4. `recently_played`, `top_artists`, `top_tracks`, `recommendations` (condicional). Fonte: `src/ui/home.rs:96`.

## Abas

- Três abas por `TABS = [None, Some("editorial"), Some("uploads")]`; Uploads some com `hide_uploads_tab`. Fonte: `src/ui/home_feeds.rs:22`, `src/ui/home.rs:87`.
- Rótulos: "For you", "Staff Picks", "Uploads". Fonte: `src/ui/home_feeds.rs:52`.
- Estilo: 14/22 medium, 16 de vão, ativa branca com underline de 2, demais cinza, hairline na linha. Fonte: `src/ui/home.rs:109`.
- Abas Staff Picks/Uploads leem feeds v2 `editorial` e `uploads` via `HomeTab`. Fonte: `src/ui/home_feeds.rs:61`.
- Cartões de Staff Picks/Uploads usam mesma prateleira do For you; grade compacta de músicas e cartões "Featured". Fonte: `src/ui/home_feeds.rs:101`.

## Módulos e cartões

- Tile de atalho: 60 de altura, arte 44. Fonte: `src/ui/home.rs:141`.
- Grade compacta de músicas: linhas de 72, capa 56, até 3 colunas, mín 200, vão 32, 3 linhas. Fonte: `src/ui/home_feeds.rs:31`.
- Cartão "Featured" (promos editoriais): proporção 400/550, vão 16. Fonte: `src/ui/home_feeds.rs:47`.
- Prateleiras têm cabeçalho com "View all", setas de paginação e subtítulo/info. Fonte: `src/ui/home_feeds.rs:117`, `src/ui/explore.rs:141`.
- Clique em View all abre página de dados (`pages/data…` ou `single-module-page`) ou módulo. Fonte: `src/ui/explore.rs:34`.

## Dados e estados

- Dados: `ApiRequest::Home`, `ApiRequest::HomeTab { feed }`. Fonte: `src/backend.rs:1910`, `src/backend.rs:3867`.
- Estado: `Loadable` por feed; skeleton de prateleira enquanto carrega; `error_row` com nova tentativa; `pending` desenha skeleton inline. Fonte: `src/ui/home_feeds.rs:74`.
- Recentes/top/recomendações vêm de `home.recently_played`, `home.top_artists`, `home.top_tracks`, `home.recommendations`. Fonte: `src/model.rs:777`.
- Menus por linha/cartão: play, fila, playlist, coleção, rádio, artista, share, download. Ver `05-detalhe.md` e `src/ui/menus.rs:1002`.

## 02.2 Explore — objetivo

Navegação por catálogo: gêneros, humores, décadas, New/Top/Vídeos, páginas de módulo e páginas de dados.

- Rota: `Page::Shelf("pages/explore")`; constante `PATH`. Fonte: `src/ui/explore.rs:21`.
- `is_explore` cobre Explore e páginas de módulo (não dados). Fonte: `src/ui/explore.rs:28`.
- Módulo = `pages/genre_*` etc.; dados = `pages/data*`, `pages/single-module-page*`, `v2/*`. Fonte: `src/ui/explore.rs:34`.

## Anatomia

1. Título 27 bold + vão 24 até o primeiro módulo. Fonte: `src/ui/explore.rs:44`, `src/ui/explore.rs:120`.
2. Linhas de pills (cloud): 46 altura, 20 vão, fundo `#323232`, cantos 12. Fonte: `src/ui/explore.rs:43`.
3. Grade de links com ícone: 3 colunas, linhas de 58. Fonte: `src/ui/explore.rs:48`.
4. Prateleiras de cartões com setas + "View all".
5. Tabelas de faixas (5 linhas antes do View all). Fonte: `src/ui/explore.rs:52`.
6. Página de dados: uma grade ou uma tabela. Fonte: `src/ui/explore.rs:249`.

## Gêneros, humores, décadas, New/Top/Vídeos

- Módulos vêm do JSON da página TIDAL, na ordem do servidor. Fonte: `src/ui/explore.rs:138`.
- Links com ícone incluem New (`pages/new`), Top (`pages/top`), Videos (`pages/videos`), HiRes (`pages/hires`), Clean Content. Fonte: `src/ui/explore.rs:449`, `src/ui/explore.rs:572`.
- Promos viram cartões editoriais largos ("Featured"/"WATCH"). Fonte: `src/ui/explore.rs:189`.
- Vídeos em 16:9, quatro ou mais por linha. Fonte: `src/ui/explore.rs:194`.
- Abertura de módulo guarda título em `page_titles` para o cabeçalho. Fonte: `src/ui/explore.rs:55`.

## Medidas (resumo)

| Elemento | Medida | Fonte |
|---|---|---|
| Coluna Home | máx 1500, 40 entre blocos | `src/ui/home.rs:40` |
| Abas Home | 14/22, vão 16, underline 2 | `src/ui/home.rs:109` |
| Tile atalho | 60 altura, arte 44 | `src/ui/home.rs:141` |
| Grade compacta | linha 72, capa 56, 3 col, vão 32 | `src/ui/home_feeds.rs:31` |
| Featured | aspecto 400/550, vão 16 | `src/ui/home_feeds.rs:47` |
| Título Explore | 27 bold, vão 24 | `src/ui/explore.rs:120` |
| Pills | 46 altura, vão 20 | `src/ui/explore.rs:43` |
| Links | 3 col, linha 58 | `src/ui/explore.rs:48` |
| Tabela módulo | 5 linhas | `src/ui/explore.rs:52` |

## Estados

- Vazio: módulos vazios somem; `pending` mostra skeleton. Fonte: `src/ui/explore.rs:174`.
- Loading: 3 skeletons de pills ou prateleira + faixas. Fonte: `src/ui/explore.rs:90`.
- Erro: `error_row` com retry para a página. Fonte: `src/ui/explore.rs:76`.
- Offline: Home usa blank offline; Explore sem `network_reachable` cai em skeleton/erro conforme `Loadable`. `WIP` para texto exato do Explore offline (não observado fora do Home).

## Ações e dados

- Ações: `Open(Page::Shelf)`, `PlayContext`, `ShufflePlay`, menus, `LoadMore` em dados. Fonte: `src/ui/explore.rs:56`.
- Dados: páginas em `app.shelf_pages[path]`; títulos em `app.page_titles`. Fonte: `src/ui/explore.rs:74`.
- Endpoints: `Shelf`/páginas TIDAL; Home via `ApiRequest::Home/HomeTab`; faixas via `ArtistTopList/AlbumTracks/MixTracks` nas páginas de detalhe. Fonte: `src/backend.rs:3540`.

## Atalhos

- Navegação padrão do shell; sem atalho próprio além de abrir Explore pela sidebar/atalho de Home. `WIP` (não observado binding direto para Explore).

## Lacunas

- Nomes exatos de todos os gêneros/humores/décadas: dados do servidor, não fixos no código. Não inventar lista.
