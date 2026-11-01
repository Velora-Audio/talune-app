# Biblioteca e Coleção — tidalfast canônico

## Objetivo

Guardar e rever coleção: Mixes, Playlists, Álbuns, Faixas (Tracks), Vídeos, Perfis, Compras, Save for Later, Baixados, Uploads.

Rotas (`src/model.rs:168`):

| Aba | Rota |
|---|---|
| Mixes & Radio | `mixes` |
| Playlists | `playlists` |
| Álbuns | `albums` |
| Faixas | `liked` (`Tracks` na UI) |
| Vídeos | `videos` |
| Perfis | `artists` (`Profiles` na UI) |
| Compras | `purchases` |
| Save for Later | `save-for-later` |
| Baixados | `downloaded` |
| Uploads | `uploads` |

Ordem canônica do submenu no `src/ui/sidebar.rs:1630`.

## Cabeçalho padrão das páginas

- Título 27, 24 sob o header (`HERO_TOP`), filtro 32 abaixo (exceto Mixes & Radio), grade de cartões 232. Fonte: `src/ui/library.rs:21`.
- "..." ao lado do título: sort (e criar em Playlists). Fonte: `src/ui/library.rs:66`.
- Sort salvo por página (`page_sort`); escolhas por prateleira. Fonte: `src/ui/page_options.rs:19`, `src/ui/page_options.rs:118`.
- Rótulos de sort: "Created date"/"Date added", "Alphabetical"/"A-Z", "Updated date", "Artist", "Release date", "Mix type". Fonte: `src/ui/page_options.rs:41`.

## Abas e filtros por página

- Albums/Profiles/Playlists: campo "Filter albums/profiles/playlists" + grade; sort via "...". Fonte: `src/ui/library.rs:24`.
- Mixes & Radio: sem filtro; título "Mixes & Radio". Fonte: `src/ui/library.rs:40`.
- Faixas (Tracks/LikedSongs): hero + ações + tabela; ver `05-detalhe.md`. Rota `liked`. Fonte: `src/ui/collection.rs:3878`.
- Videos: grade 16:9 (mín 260, vão 24, texto 62). Fonte: `src/ui/videos.rs:15`.
- Save for Later: pills All/Albums/Tracks/Artists/Playlists/Videos. Fonte: `src/ui/save_later.rs:18`.
- Purchases: abas sublinhadas Albums/Tracks (não pills). Fonte: `src/ui/purchases.rs:35`.
- Downloaded: fila + coleções + tabela de faixas; ver abaixo.
- Uploads: grade própria + pílula "+ Upload". Fonte: `src/ui/uploads.rs:31`.

## Ordenação

- Sidebar (Playlists): `LibrarySort` por prateleira; modos inválidos ocultos; `Local` usa arrasto. Fonte: `src/ui/sidebar.rs:505`.
- Páginas: `PageSort::choices(shelf)`; `needs_whole_list` exceto `Added`. Fonte: `src/ui/page_options.rs:118`, `src/ui/page_options.rs:151`.
- Views: `album_view` (nome/artista/lançamento), `artist_view` (A-Z), `mix_view` (nome/tipo). Fonte: `src/ui/page_options.rs:159`.

## Listas e capas

- Grade virtual de cartões 232; texto sob cartão 102 (álbum), 74 (artista), 111 (mix). Fonte: `src/ui/library.rs:14`.
- Cartão: capa, título, subtítulo (artistas), meta (ano); artista com capa retrato; mix com até 2 linhas. Fonte: `src/ui/library.rs:97`.
- Play/pausa no hover; menu de contexto por cartão; arrasto como origem. Fonte: `src/ui/library.rs:117`.
- Vídeos: cartão 16:9 toca vídeo e os seguintes como músicas; menu põe na fila ou abre site. Fonte: `src/ui/videos.rs:1`.
- Rodapé padrão: loading, erro, "carregar mais", vazio com ícone. Fonte: `src/ui/videos.rs:57`.

## Textos de vazio (evidência curta)

- Albums: "No saved albums" / "Saved albums appear here." Fonte: `src/ui/library.rs:27`.
- Profiles: "No followed artists" / "Followed artists appear here." Fonte: `src/ui/library.rs:34`.
- Playlists: "Playlists" / "Create a playlist". Fonte: `src/ui/library.rs:40`.
- Mixes: "No mixes yet" / "Mixes and radios you add to your collection appear here." Fonte: `src/ui/library.rs:47`.
- Videos: "No favourite videos" / "Videos you favourite on TIDAL appear here." Fonte: `src/ui/videos.rs:57`.
- Videos vazio total: marca 96 + texto + botão "View TIDAL's top videos" (`pages/mymusic_recommended_videos`). Fonte: `src/ui/videos.rs:77`, `src/ui/videos.rs:144`.
- Save for Later: um texto por aba ("You haven't saved anything…"). Fonte: `src/ui/save_later.rs:30`.
- Purchases: "No purchases" + "Discover music uploaded directly by artists." + "View Uploads". Fonte: `src/ui/purchases.rs:74`.

## Save for Later

- Abas com pills; linhas em cache por revisão/aba. Fonte: `src/ui/save_later.rs:70`.
- Cartão por item salvo (`save_later::card`). Fonte: `src/ui/purchases.rs:58`.
- Entrada de menu: "Save for Later" / "Remove from Save for Later". Fonte: `src/ui/menus.rs:739`.

## Purchases

- Duas abas; lista de `app.purchases`; ilegíveis geram erro "Some purchases couldn't be shown." Fonte: `src/ui/purchases.rs:51`, `src/ui/purchases.rs:66`.
- Vazio com botão para Uploads (`OpenUploads`). Fonte: `src/ui/purchases.rs:94`.
- Endpoint: `ApiRequest::Purchases`. Fonte: `src/backend.rs:3780`.

## Baixados (Downloaded)

- Partes: fila com progresso/controles, coleções inteiras (álbum/playlist/mix/artista), tabela de faixas. Fonte: `src/ui/downloads.rs:1`.
- Linha da fila: 56 altura, capa 40. Fonte: `src/ui/downloads.rs:14`.
- Coleção abre sua página (`album/playlist/mix/artist` por URI). Fonte: `src/ui/downloads.rs:17`.
- Offline: títulos "You're offline" / "Offline mode is on" + hints; banner com "Go online". Fonte: `src/ui/downloads.rs:34`, `src/ui/downloads.rs:95`.
- Menu: "Download" / "Remove download". Fonte: `src/ui/menus.rs:764`.
- Toggle de Download no header de álbum/playlist/mix quando aplicável. Fonte: `src/ui/collection.rs:865`.

## Uploads

- Grade com texto 84 (título, artista, acesso, contagem); placeholder `#373737`; coluna de capa 142, vão 20. Fonte: `src/ui/uploads.rs:18`.
- Pílula branca "+ Upload" quando há itens; página vazia tem próprio botão; arrastar arquivos abre fluxo. Fonte: `src/ui/uploads.rs:62`, `src/ui/uploads.rs:38`.
- Diálogos: Organize, Add to existing album, detalhes do release/faixas, Edit name, delete. Fonte: `src/ui/uploads.rs:1`.
- Erro: "An error occurred while loading your uploads…" Fonte: `src/ui/uploads.rs:89`.

## Estados

- `Loadable::{NotLoaded, Loading, Loaded, Failed}` em todas as listas. Fonte: `src/model.rs:370`.
- Skeletons: `loading`, `shelf`, `track_rows`, `list_rows`, `collection_grid`, `page_header`. Ex.: `src/ui/library.rs:139`, `src/ui/search.rs:103`.
- Erro com retry via `error_row`; vazio via `empty_state`. Fonte: `src/ui/videos.rs:57`.
- Offline sem dados: `offline_blank`, nunca placeholder infinito. Fonte: `src/ui/downloads.rs:60`.

## Ações e dados

- Ações: `Open`, `PlayContext`, `ShufflePlay`, `ToggleSaved`, `ToggleSavedVideo`, `ToggleSaveLater`, `SetSaveLaterTab`, `SetPageSort`, `LoadMore`, `DownloadOffline`, `RemoveOffline`, `Upload`, `OpenUploads`. Fontes: `src/model.rs:1702`, `src/ui/menus.rs:705`.
- Dados: `library.{playlists, albums, artists, mixes, videos}`, `purchases`, `save_later`, `downloads`, `uploads`. Fonte: `src/model.rs:712`.
- Endpoints: coleções, `Purchases`, `HomeTab(uploads)`, `PlaylistFolders`, itens por página. Fonte: `src/backend.rs:3692`.

## Atalhos

- `Ctrl/Cmd+L` abre Tracks; `Ctrl/Cmd+B` sidebar; demais do shell. Fonte: `src/ui/keys.rs:55`.
- Sem ordenação por teclado observada. `WIP`.

## Lacunas

- Medida exata da grade 232 (mín vs fixo) e `COLLECTION_CARD_MIN`: não extraído com precisão; `WIP`.
- Contagem de colunas responsiva da grade de coleção: não observada; `WIP`.
