# Detalhe — tidalfast canônico

Rotas (`src/model.rs:168`): `playlist:{id}`, `album:{id}`, `albumcredits:{id}`, `artist:{id}`, `toptracks:{id}`, `artistsection:{id}:{sec}`, `mix:{id}`, `radio:{seed}`, `profile:{id}`, `shelf:{path}`.

## Padrão hero + ações + tabela

- Hero: capa 240, 13/24 sob o header, raio 2 com sombra, dados 32 à direita, centralizado na capa. Fonte: `src/ui/collection.rs:66`, `src/ui/collection.rs:141`.
- Título encolhe de 32 até 18; página ≤720 envolve; `<600` empilha (capa 192 no stack de playlist). Fonte: `src/ui/collection.rs:163`, `src/ui/collection.rs:317`, `src/ui/collection.rs:1593`.
- Byline com avatar do dono; playlist própria termina em "Add collaborator". Fonte: `src/ui/collection.rs:36`, `src/ui/collection.rs:494`.
- Meta em maiúsculas ("12 TRACKS (52:22)", ano) + selo de qualidade. Fonte: `src/ui/collection.rs:38`.
- Controles: Play branca + Shuffle cinza, botões legendados (Add/Added, Credits, Share, More), 8 de vão; estreita mantém só primeiro + More. Fonte: `src/ui/collection.rs:771`, `src/ui/collection.rs:999`.
- Pills: largura 160 (114 estreita, mín 96); redonda 58; botão 80; ícone 48. Fonte: `src/ui/collection.rs:1575`.
- Vão hero→controles 48; controles→tabela 48; tabela header 36; volume 36/64. Fonte: `src/ui/collection.rs:1376`, `src/ui/collection.rs:1961`.
- Filtro de faixas sob os controles onde há (`filter_field`). Fonte: `src/ui/collection.rs:928`.
- Tabela com colunas `#/Title/Artist/Album/Duration` conforme sort; volumes com cabeçalho. Fonte: `src/ui/collection.rs:1924`.

## Artista

- Entrada `artist::show`; usa preview conhecido enquanto carrega. Fonte: `src/ui/artist.rs:23`.
- Hero próprio (não o genérico); perfil próprio (`own_profile`) com layout separado. Fonte: `src/ui/artist.rs:35`, `src/ui/artist.rs:465`.
- Ações: Play, Shuffle, Follow/Following (único controle ciano), Artist radio, Share, More. Fonte: `src/ui/artist.rs:816`.
- Bio com "Biography" em diálogo (retrato redondo, texto rolável, fonte). Links abrem artista/álbum. Fonte: `src/ui/artist.rs:658`, `src/ui/artist.rs:556`.
- Seções: Top Tracks (título 19, 5 linhas de 54 sem coluna `#`, cover toca; View all → `ArtistTopTracks`); Discografia (Albums, EPs & Singles, Compilations, Appears on); Playlists editoriais; Videos; Credits; Similar. Fonte: `src/ui/artist.rs:52`, `src/ui/artist.rs:930`, `src/ui/artist.rs:189`.
- View all de seção abre `ArtistSection`. Fonte: `src/ui/artist.rs:215`.
- Seguidores via `ArtistFollowers`; contagem formatada. Fonte: `src/ui/artist.rs:432`.
- Endpoints: `Artist`, `ArtistBio`, `ArtistFollowers`, `ArtistModules`, `ArtistVideos`, `ArtistTopTracks/TopList`, `ArtistAlbums`, `ArtistModuleAll`. Fonte: `src/backend.rs:3829`.

## Álbum

- Entrada `collection::album`; hero com avatar do álbum; meta ano; review em diálogo; Credits abre `AlbumCredits` (abas: cartões de faixas + Info). Fonte: `src/ui/collection.rs:3416`, `src/ui/collection.rs:1070`, `src/ui/collection.rs:901`.
- Ações: Play/Shuffle, Add/Added, Credits, Share, More, Download. Fonte: `src/ui/collection.rs:3733`.
- Prateleiras do álbum (`AlbumShelves`) abaixo da tabela. Fonte: `src/backend.rs:3887`.
- Endpoints: `Album`, `AlbumTracks`, `AlbumReview`, `AlbumCredits`, `AlbumShelves`. Fonte: `src/backend.rs:3902`.

## Playlist e Tracks

- Entrada `collection::playlist`; hero empilhado em página estreita. Fonte: `src/ui/collection.rs:3186`, `src/ui/collection.rs:523`.
- Playlist própria: renomear/apagar, colaborador ("Add collaborator", "Collaborators NEW"), refresh no More. Fonte: `src/ui/collection.rs:49`, `src/ui/collection.rs:1220`, `src/ui/menus.rs:248`.
- Tabela preserva slots do servidor (gaps) e posições; cache com geração/revisão. Fonte: `src/model.rs:17`.
- Tracks (`liked`): mesma base de playlist; Play retoma coleção. Fonte: `src/ui/collection.rs:3878`.
- Top Songs (`top-songs`) e Fila (`queue`) usam mesma tabela; ver rotas em `src/model.rs:169`.
- Endpoints: `Playlist`, `PlaylistItems`, `PlaylistSample`, `PlaylistRecommendations`. Fonte: `src/backend.rs:3581`.

## Mix e Rádio

- Mix (`ui/radio.rs:mix`): hero com `title_color` do TIDAL; faixas via `Mix`/`MixTracks`. Fonte: `src/ui/radio.rs:181`, `src/backend.rs:3552`.
- Rádio (`radio`): kind "Radio", byline "based on" com link para a seed, nome via `radio_name` ou "Radio". Fonte: `src/ui/radio.rs:22`, `src/ui/radio.rs:337`.
- Ações: Play/Shuffle, "Save as playlist", refresh (`reload`), Share. Fonte: `src/ui/radio.rs:318`.
- Seed resolve por `station_uri`/`uri_kind`; página inválida cai em `from_uri`. Fonte: `src/ui/radio.rs:24`, `src/ui/radio.rs:56`.

## Vídeo (detalhe via grade/player)

- Sem rota `video:{id}` no `Page`; vídeo toca pela grade/player e abre `https://listen.tidal.com/video/{id}`. Fonte: `src/ui/videos.rs:21`, `src/model.rs:109`.
- Grade: miniatura 16:9 + título/artista (texto 62); tocar leva o vídeo e os seguintes. Fonte: `src/ui/videos.rs:15`.
- Menu: "Add/Remove from My Collection" (vídeo), fila, abrir site. Fonte: `src/ui/menus.rs:705`.
- Página cheia do player em `now_playing_video`/`luna_video`; PiP com estado próprio. Fonte: `src/ui/mod.rs:37`.

## Perfil

- Foto 240 (160 em página ≤720), redonda salvo tema; nome + Followers/Following quando TIDAL dá; link My Activity; playlists públicas. Fonte: `src/ui/profile.rs:16`, `src/ui/profile.rs:39`.
- Rota `profile:{id}`; própria conta resolve para artista quando aplicável. Fonte: `src/model.rs:199`, `src/app.rs:1447`.

## Context menu (padrão)

- Faixa (`item_menu`): Play next, Add to queue, Add to playlist, Remove from playlist (própria), Add/Remove My Collection, Save for Later, Go to track radio, Go to album, Credits, Go to artist, Share; depois Download e plugins; "Remove from queue" só na fila. Fonte: `src/ui/menus.rs:1002`.
- Cabeçalhos: Share com submenu ("Share with anyone" + links conforme URI e posse); Add to playlist com "Create new playlist", "Show all playlists", "RECENT". Fonte: `src/ui/menus.rs:342`, `src/ui/menus.rs:491`.
- Go to artist: direto ou submenu por artista. Fonte: `src/ui/menus.rs:677`.
- Largura de menu em `MENU_WIDTH`; linhas 48 (criar) e 42 (share). Fonte: `src/ui/menus.rs:32`, `src/ui/menus.rs:197`.

## Estados

- `Loadable` por página; preview conhecido (`loading_preview`) antes do dado. Fonte: `src/ui/mod.rs:445`, `src/ui/artist.rs:23`.
- Skeleton: `page_header`, `shelf`, `track_rows`, `collection_grid`. Fonte: `src/ui/profile.rs:30`.
- Erro: `error_row` com retry da página. Fonte: `src/ui/profile.rs:24`.
- Offline sem dado: `offline_blank`; Downloads tem fila/coleções locais. Fonte: `src/ui/downloads.rs:60`.
- Bloqueio por conteúdo/filtro: linha cinza, sem play. Fonte: `src/ui/search.rs:573`.

## Dados e atalhos

- Páginas em `playlist_pages/album_pages/artist_pages/radio_pages/profiles/shelf_pages`; revisão por `ensure_loaded/load_more`. Fonte: `src/app.rs:2985`.
- Atalhos: `B` salva faixa atual; `Ctrl/Cmd+Shift+A/B` abrem artista/álbum atual; Espaço play/pausa. Fonte: `src/ui/keys.rs:33`, `src/ui/keys.rs:112`.

## Lacunas

- Mix: selo/tipo exato e capa animada (`videoCover`) fora do hero genérico: `WIP`.
- Credits do álbum além de abas citadas: detalhe de campos em `album_credits.rs`, não expandido aqui; `WIP`.
