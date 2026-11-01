# Busca — tidalfast canônico

## Objetivo

Buscar no catálogo TIDAL e abrir resultados; com campo vazio, mostrar buscas recentes locais.

- Rota: `Page::Search` (`"search"`). Fonte: `src/model.rs:172`.
- Entrada: `search::show`; campo global fica na topbar. Fontes: `src/ui/search.rs:17`, `src/ui/topbar.rs:341`.

## Anatomia

1. Campo global na topbar (largura ideal/máx 280, +120 com foco, piso 130, mín 80). Fonte: `src/ui/topbar.rs:31`.
2. Dropdown sob o campo (vão 17) com recentes, sugestões e hits diretos. Fonte: `src/ui/search.rs:1089`.
3. Página: pills de escopo, hairline, correção "Did you mean", lista "Top results" ou grade por filtro.
4. Página vazia (sem commit): lista "Recent Searches" local, até 10 linhas. Fonte: `src/ui/search.rs:330`.

## Campo, commit e dropdown

- `query` (digitado) vs `committed` (buscado); `typed_at` marca digitação; `dropdown` abre ao digitar. Fonte: `src/ui/topbar.rs:388`.
- `FocusSearch` foca o campo; `/` também foca fora de texto. Fonte: `src/ui/keys.rs:53`.
- Dropdown lista, na ordem: recentes (todas com campo vazio, senão as que começam com o texto), sugestões do TIDAL, hits diretos. Fonte: `src/ui/search.rs:1030`.
- Medidas: linha recente 72, cabeçalho 48, linha de texto 56, hit 72, margem inferior 12; 16 hits; página mostra 10 recentes e dropdown 3 recentes digitados. Fonte: `src/ui/search.rs:1043`.
- Teclado: Up/Down percorrem linhas; Enter abre a linha (e o campo não busca junto); Escape fecha. Fonte: `src/ui/search.rs:1116`, `src/ui/search.rs:1191`.
- Altura do dropdown limitada pela tela (`dropdown_height`). Fonte: `src/ui/search.rs:1084`.

## Abas e escopo (filtros)

- Pills na ordem TIDAL: Top results, Profiles, depois faixas/álbuns/playlists conforme o ranking, Uploads após Tracks, Videos por último. Fonte: `src/ui/search.rs:229`.
- Filtros: `All, Artists, Songs, Albums, Playlists, Uploads, Videos` (Profiles = Artists na UI). Fonte: `src/model.rs:826`.
- Píl acesa só em filtro estreito; em Top results todas ficam cinza. Fonte: `src/ui/search.rs:41`.
- Pills com wrap; hairline 24 abaixo e resultados 8 depois. Fonte: `src/ui/search.rs:36`, `src/ui/search.rs:55`.
- Ação: `SetSearchFilter`. Fonte: `src/ui/search.rs:52`.

## Sugestões, correção e histórico

- Sugestões do catálogo aparecem no dropdown; "Did you mean" aparece quando a correção difere além de caixa. Fonte: `src/ui/search.rs:172`, `src/ui/search.rs:183`.
- Clicar na sugestão dispara `Action::Search(sugestão)`. Fonte: `src/ui/search.rs:225`.
- Histórico local: itens abertos a partir da busca (artista/álbum/playlist/faixa/vídeo), até 12, com arte 48 e linha sob o nome. Fonte: `src/recent_searches.rs:15`, `src/recent_searches.rs:33`.
- Armazenado em `settings.json` (`recent_items`); funciona offline e na próxima abertura; queries antigas (`search_history`) não são listadas. Fonte: `src/recent_searches.rs:1`.
- Página vazia com histórico vazio mostra empty state "Search TIDAL". Fonte: `src/ui/search.rs:349`.
- Cabeçalho "Recent Searches" com limpar; linha 72 clicável. Fonte: `src/ui/search.rs:1351`, `src/ui/search.rs:1443`.

## Resultados

- Top results: lista única misturando melhor match + faixas/artistas/álbuns/playlists/vídeos, com dedupe e entrelaçamento (2 faixas por álbum/perfil/playlist). Fonte: `src/ui/search.rs:414`.
- Linha mostra: capa (artista redonda), título, selos explicit/IA, seta de upload independente, kind ("Album"/"Track"/"Playlist"/"Video"), nomes com páginas, meta (ano). Bloqueado por filtro de conteúdo fica cinza e não toca. Fonte: `src/ui/search.rs:375`.
- Filtros dedicados: Songs/Uploads em tabela cheia; Artists/Albums/Playlists em grade; Videos em grade 16:9. Fonte: `src/ui/search.rs:147`.
- Gênero do resultado pode virar cartão antes da lista. Fonte: `src/ui/search.rs:141`.
- Faixa toca via `PlayContext`; vídeo abre no player web TIDAL. Fonte: `src/ui/search.rs:399`.
- Menus por linha: álbum/artista/playlist/faixa. Fonte: `src/ui/search.rs:406`.

## Ordenação

- Sem controle de ordenação na busca; ordem é o ranking do servidor + regra de pills. `WIP` para sort manual (não observado).
- Filtros de conteúdo (explicit) afetam exibição, não a ordem. Fonte: `src/ui/search.rs:573`.

## Estados

- Digitando: resultados anteriores mantidos enquanto novos chegam. Fonte: `src/ui/search.rs:92`.
- Loading: skeletons de 6 linhas (84/64). Fonte: `src/ui/search.rs:95`.
- Erro: `error_row` com retry. Fonte: `src/ui/search.rs:96`.
- Vazio: "No results for {query}" + "Check the spelling, or try fewer words." Fonte: `src/ui/search.rs:122`.
- Offline: `offline_blank_with` ("Search needs a connection…") e página recente usa blank offline. Fonte: `src/ui/search.rs:81`, `src/ui/search.rs:334`.

## Dados e endpoints

- Estado: `SearchState { query, committed, typed_at, filter, results, catalogue_pending, playlists_pending, error, focus_requested, dropdown }`. Fonte: `src/model.rs:866`.
- Endpoint: `ApiRequest::Search { query, serial }`. Fonte: `src/backend.rs:1909`.
- Recentes: `recent_searches::RecentSearch`; limite 12; artes 64/160. Fonte: `src/recent_searches.rs:15`, `src/recent_searches.rs:20`.

## Atalhos

- `Ctrl/Cmd+F` ou `/` foca; Up/Down/Enter/Escape no dropdown; `Alt` não se aplica aqui. Fontes: `src/ui/keys.rs:53`, `src/ui/search.rs:1116`.

## Lacunas

- Biblioteca local não entra no escopo da busca; só catálogo + uploads. Confirmado pelos filtros (`Uploads` separado).
- Sem busca por letra/perfil próprio além de `Page::Profile` via resultado. `WIP`.
