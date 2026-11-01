# Shell e navegação — tidalfast canônico

Fonte: `CIoudGuy__tidalfast`. Sem `src/config.rs` no ref; configuração canônica é `src/settings.rs`.

## Objetivo

Descrever janela, sidebar, top bar e navegação global. Telas de conteúdo ficam nos arquivos 02–05.

## Janela e moldura

- Tamanho mínimo: `MAIN_MIN_SIZE = [760.0, 520.0]`. Fonte: `src/window.rs:118`.
- Barra de título própria com 28 de altura. Fonte: `src/ui/titlebar.rs:17`.
- Conteúdo central usa `main_min_width`: sidebar + painel direito + página, com mínimo da janela. Fonte: `src/ui/mod.rs:304`.
- Largura mínima da sidebar cheia: 210. Fonte: `src/ui/mod.rs:332`.
- Largura padrão da sidebar: 240. Fonte: `src/settings.rs:611`.
- Rail colapsado: 72 de largura. Fonte: `src/ui/sidebar.rs:14`.

## Sidebar — dois modos

### Modo cheio

- Anatomia de cima para baixo: marca/logo, grupo de navegação fixo, cabeçalho "All playlists" com criar/ordenar, lista rolável de playlists.
- Cabeçalho do painel tem 58 de altura; logo a 36 da esquerda; botão colapsar 28 à direita. Fonte: `src/ui/sidebar.rs:2040`.
- Navegação fixa: linhas de 40 de altura. Fonte: `src/ui/sidebar.rs:2026`.
- Altura da navegação fixa varia com Uploads visível e Coleção expandida. Fonte: `src/ui/sidebar.rs:2016`.
- Lista mantém no mínimo cabeçalho (54) mais três linhas (52 cada). Fonte: `src/ui/sidebar.rs:2030`.
- Se a janela aperta, navegação rola junto com a lista para tudo continuar alcançável. Fonte: `src/ui/sidebar.rs:2071`.

### Rail (colapsado)

- Largura 72, botões de 40, capas de playlist em caixas de 52. Fontes: `src/ui/sidebar.rs:14`, `src/ui/sidebar.rs:15`, `src/ui/sidebar.rs:17`.
- Topo: marca que vira seta de expandir no hover. Fonte: `src/ui/sidebar.rs:630`.
- Ícones: Music (Home), Globe (Explore), Feed, Upload, Collection, botão criar, capas das playlists. Fonte: `src/ui/sidebar.rs:661`.
- Cabeçalho "All playlists" encolhe para só o botão criar (24). Fonte: `src/ui/sidebar.rs:679`.
- Scroll da rail esconde a barra e usa linhas virtuais de 52. Fonte: `src/ui/sidebar.rs:709`.
- Contexto tocando mostra selo de volume sobre a capa. Fonte: `src/ui/sidebar.rs:762`.

## Itens de navegação

- Grupo principal: Music (Home), Explore, Feed, Upload; depois Collection. Fonte: `src/ui/sidebar.rs:1745`.
- Music abre `Page::Home`; Explore abre `Page::Shelf("pages/explore")`. Fonte: `src/ui/sidebar.rs:1751`, `src/ui/sidebar.rs:1764`.
- Feed e Upload têm linhas próprias com suporte a rail. Fonte: `src/ui/sidebar.rs:1777`.
- Upload some quando `hide_uploads_tab` está ligado. Fonte: `src/ui/sidebar.rs:2017`.

## Submenu Coleção

- Ordem canônica (9 itens): Mixes & Radio, Playlists, Albums, Tracks, Videos, Profiles, Purchases, Save for Later, Downloaded. Fonte: `src/ui/sidebar.rs:1630`.
- Rótulos localizados: "Mixes & Radio", "Playlists", "Albums", "Tracks", "Videos", "Profiles", "Purchases", "Save for Later", "Downloaded". Mesma fonte.
- Flyout: 190 por 40 por item, abre ao lado da linha com hover/foco. Fonte: `src/ui/sidebar.rs:1658`.
- Clique na linha Collection abre LikedSongs (Tracks). Fonte: `src/ui/sidebar.rs:1676`.
- Opção "Show collection in sidebar" troca flyout por 9 linhas próprias sob cabeçalho "Collection". Fonte: `src/ui/sidebar.rs:1780`.
- Rotas: `mixes`, `playlists`, `albums`, `liked`, `videos`, `artists`, `purchases`, `save-for-later`, `downloaded`. Fonte: `src/model.rs:175`.

## Lista de playlists (Your Library)

- Cabeçalho "All playlists" (54 de altura) com criar em x+192 e ordenar em x+220, botões de 24. Fonte: `src/ui/sidebar.rs:1933`.
- Criar oferece "Playlist" ou "Folder". Fonte: `src/ui/sidebar.rs:1972`.
- Linha padrão: 52 de altura, capa, nome, subtítulo. Fonte: `src/ui/sidebar.rs:12`.
- Capa da linha: ver `ROW_ART`; grade do sidebar usa `sidebar_grid`. Fontes: `src/ui/sidebar.rs:1290`, `src/settings.rs:383`.
- Filtro de texto e filtro de posse aplicados antes de ordenar e pins. Fonte: `src/ui/sidebar.rs:2033`.
- Ordenação por prateleira via `LibrarySort`; menu só mostra modos suportados. Fonte: `src/ui/sidebar.rs:505`.
- Ordem local por arrasto em `sidebar_order`; pins em `pinned_contexts`; Liked Songs com pin próprio. Fonte: `src/settings.rs:641`.
- Pastas: linha de pasta com nome, contagem e estado colapsado; indent por profundidade; playlists fixadas saem das pastas. Fonte: `src/ui/sidebar.rs:372`.
- Arrastar solta em linha de pasta ou slot; pasta do slot resolve pelo dono. Fonte: `src/ui/sidebar.rs:315`, `src/ui/sidebar.rs:449`.
- Menu de contexto e play na capa por linha (play/pausa, retomar no lugar). Fonte: `src/ui/sidebar.rs:78`.

## Top bar

- Contém: setas voltar/avançar, campo de busca, selos (update/atividade), avatar/conta. Fonte: `src/ui/topbar.rs:237`.
- Medidas: esquerda 16, direita 12, vão 16; busca ideal/máx 280, cresce 120 com foco (280 para 400), piso 130, mínimo 80; avatar 32; botão 19+12; spinner 15; selo com padding 12. Fonte: `src/ui/topbar.rs:31`.
- Largura mínima da barra considera campo mínimo, spinner e dois selos como ícone. Fonte: `src/ui/topbar.rs:77`.
- Busca nunca passa da metade da sala nem invade os controles; selos colapsam para ícone antes do campo ilegível. Fonte: `src/ui/topbar.rs:101`.
- Campo cresce com animação de 0,1 s no foco. Fonte: `src/ui/topbar.rs:17`.
- Dropdown abre sob o campo com vão de 17; detalhes no `03-busca.md`. Fonte: `src/ui/search.rs:1089`.
- Conta: avatar 32 abre menu com TIDAL (account/tidal.com/help/terms/privacy/marketplace), Log out em vermelho e Luna Settings em ciano. Fonte: `src/ui/topbar.rs:53`.
- Título da página para temas via `header_tab`; controles de janela reservados no cálculo. Fonte: `src/ui/topbar.rs:176`.

## Estados

- Deslogado: só titlebar, login, update, toasts e controles de janela. Fonte: `src/ui/mod.rs:110`.
- Offline: páginas mostram blank offline; banner "Go online" quando `offline_mode`. Fonte: `src/ui/downloads.rs:60`, `src/ui/downloads.rs:95`.
- Carregando: skeletons por seção; erro via `error_row` com nova tentativa. Ex.: `src/ui/sidebar.rs:714`, `src/ui/search.rs:91`.

## Ações e dados

- Ações: `Open(Page)`, `Back`, `Forward`, `ToggleSidebar`, `FocusSearch`, `EndSearchRun`, `SetSearchFilter`, `SetLibrarySort`, `ToggleFolder`, `LoadMore`, `SetOfflineMode`. Fontes: `src/model.rs:1702`, `src/ui/sidebar.rs:2050`, `src/ui/topbar.rs:281`.
- Dados: `library.playlists` (`Loadable`), `library.folders`, `settings.sidebar_*`, `page_titles`, `background_activity`, `update`. Fontes: `src/model.rs:712`, `src/settings.rs:372`, `src/ui/topbar.rs:302`.

## Atalhos

- `Ctrl/Cmd+B` sidebar; `Ctrl/Cmd+F` ou `/` buscar; `Alt+Left/Right` voltar/avançar; mouse extra 1/2 também. Fonte: `src/ui/keys.rs:53`, `src/ui/keys.rs:84`, `src/ui/keys.rs:140`.
- `Ctrl/Cmd+H` Home; `Ctrl/Cmd+L` Tracks; `Ctrl/Cmd+,` Settings; `Ctrl/Cmd+W` fechar; `Ctrl/Cmd+Q` sair; `Ctrl/Cmd+/` ou `?` atalhos. Fonte: `src/ui/keys.rs:55`.
- Espaço toca/pausa; `M` mudo; `S` shuffle; `R` repeat; `Q` fila; `L` letras; `Shift+Left/Right` ±10 s; `Cmd+Left/Right/Up/Down` faixa/volume. Fonte: `src/ui/keys.rs:83`.
- `B` com foco alterna salvo da faixa atual. Fonte: `src/ui/keys.rs:112`.

## Medidas (resumo)

| Elemento | Medida | Fonte |
|---|---|---|
| Janela mínima | 760 × 520 | `src/window.rs:118` |
| Titlebar | 28 altura | `src/ui/titlebar.rs:17` |
| Sidebar cheia | 240 padrão, mín 210 | `src/settings.rs:611`, `src/ui/mod.rs:332` |
| Rail | 72 largura | `src/ui/sidebar.rs:14` |
| Linha nav | 40 altura | `src/ui/sidebar.rs:2026` |
| Linha playlist | 52 altura | `src/ui/sidebar.rs:12` |
| Busca | 280 ideal/máx, +120 foco | `src/ui/topbar.rs:33` |
| Avatar | 32 | `src/ui/topbar.rs:20` |

## Lacunas

- `src/config.rs` não existe no ref; documentado via `src/settings.rs`. Não inventar caminho.
- Paleta exata e raios além dos citados: `WIP` (tema em `src/theme.rs`, fora do escopo de telas).
