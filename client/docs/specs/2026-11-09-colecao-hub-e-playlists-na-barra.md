# Coleção em hub e playlists na barra

Data: 2026-11-09. Repo: `talune-client`. Wire: `talune-protocol` 1.20
(crate 0.18.0).
Base: `2026-11-09-colecao-biblioteca.md` e
`2026-11-05-trilho-logada-deslogada.md`.

## 1. Contexto

O grupo "Coleção" da barra lateral listava as nove áreas da biblioteca e
escondia cinco delas atrás de "Ver mais opções". A decisão do dono é enxugar o
grupo para as quatro áreas de uso diário e mover o restante para uma página-hub.
As playlists do usuário também passam a ter seção própria, com capa, em vez de
uma lista de ícones.

A primeira versão usava `library.query`, que só aceita um `kind` por chamada, e
não podia apresentar uma adição única por álbum. A wire 1.20 acrescentou
`library.recentAlbums`, resolvendo a consulta mista no core sem agrupamento nem
ordenação na UI.

## 2. Decisão

### Barra lateral

- O grupo "Coleção" mostra só, nesta ordem: Adições recentes
  (`/library/recentes`), Artistas (`/library/artistas`), Álbuns
  (`/library/albuns`) e Músicas (`/library/faixas`).
- O título "Coleção" é um link para a hub em `/library`; recolhida, a barra
  mantém os itens e o título fica oculto pela regra existente.
- O grupo expansível, o botão "Ver mais opções"/"Ver menos", o estado
  `colecaoExpandida` e a chave `talune.colecao-expandida` foram removidos.
- Playlists ficam fora do grupo, em seção própria com o mesmo estilo de título.
  Cada playlist é uma linha com capa quadrada de `--tl-size-cover-row` e nome;
  o metadado textual deixa de existir.
- Capa vem de `urlDaCapa` com o `imageId` devolvido pelo contrato e o molde
  local do esquema `talune-cover`; sem `imageId`, entra o glifo de playlist como
  placeholder.
- Recolhida, a seção de playlists mantém só a capa, centralizada, com
  `title`/`aria-label` do nome.
- Playlists vêm de `library_query` com `kind: "playlists"`, `sort: "added"` e
  `limit: 100`, por `libraryPlaylists` em `src/lib/ipc/commands.ts`, chamado no
  `App.svelte`. A linha leva para `#/detail/<id>?tipo=playlist`.

### Hub `/library`

- `/library` deixa de cair em Álbuns e vira a hub da coleção.
- A hub é uma fileira de cinco carrosséis, um por grupo, na ordem do dono:
  Adições recentes, Artistas, Álbuns, Músicas e Playlists. Cada carrossel usa
  o `Trilho` com título só para leitor de tela (`tituloVisivel={false}`),
  setas de `SetaNavegacao` e ver-mais do `VerTudo` (link `<a>` sem padding
  nem borda). O `h1` da página fica só para leitor de tela, com o foco da
  rota; sem hero, sem abas e sem subtítulo visível.
- Adições recentes consome o estado compartilhado de `library_recent_albums`
  (capas de álbum, ordem do core, limite 10) e abre álbum salvo no detalhe
  completo ou álbum parcial em `/library/recentes/:albumId`, como a página
  de recentes. Artistas, Álbuns, Músicas e Playlists consultam
  `library_query` com `sort: "added"` e limite 10, em paralelo e com falha
  isolada por grupo; Músicas toca a fila com `source { kind: "library",
  title: "Músicas" }`.
- O ver-mais abre a listagem completa do grupo e atualiza o endereço:
  `#/library/recentes` para recentes e `#/library/<grupo>/tudo` para os
  demais (`/library/:colecao/tudo`, mesma página de `/library/:colecao`).
  Vídeos, Compras, Salvar para depois e Baixados ficam fora dos carrosséis,
  sem dado simulado; Mixes e rádios entram como link para `/library/mixes`.
- Playlists, Álbuns, Artistas e Músicas levam às páginas reais.

### Adições recentes `/library/recentes`

- Rota própria, registrada antes de `/library/recentes/:albumId` e
  `/library/:colecao`.
- Sem título nem descrição visíveis: o `h1` "Adições recentes" fica só para
  leitor de tela, com `data-focus-key="route-library-recentes"`; o link
  "Ver todas as coleções" saiu na revisão da seção 7. A listagem
  `/library/:colecao` segue a mesma regra: `h1` só para leitor de tela e sem descrição visível; ordem e
  "Sincronizar" continuam, e a descrição de uma coleção em construção aparece
  só no estado vazio.
- Uma única grade de `Cartao` do tipo `album` consome `library_recent_albums`,
  1:1 com `library.recentAlbums`. A ordem é a devolvida pelo core; não há
  agrupamento, filtro ou reordenação na UI.
- A paginação usa `limit` e `offset` acumulado, com `total` e o mesmo botão
  "Carregar mais" da Coleção. Esqueleto, falha com "Tentar de novo" e vazio
  continuam honestos.
- Cada cartão tem selo discreto "Álbum salvo" ou "N faixas curtidas", usando
  `albumSaved` e a contagem de `tracks` da entrada.
- Com `albumSaved: true`, o clique abre `#/detail/<id>?tipo=album`. Com `false`,
  abre `/library/recentes/:albumId`.
- A rota de álbum parcial carrega o cabeçalho por `catalog_album`, mas a lista
  contém somente as `tracks` da entrada, na ordem do disco. A entrada navegada
  fica no estado compartilhado `RecentesAlbum`; num acesso direto, a página
  recarrega `library_recent_albums` por offset e localiza o `album.id`, sem
  filtrar as faixas.
- As faixas parciais mostram coração preenchido. Tocar uma faixa ou Reproduzir
  usa somente os ids dessa lista, com `QueueSource` tipada de álbum.

### Apresentação

- Componentes reaproveitados: `Cartao`, `Trilho`, `LinhaFaixa`, `Esqueleto`,
  `Falha` e `Vazio`.
- Cores, espaços, raios e tipografia vêm dos tokens `--tl-*`. Nenhuma cor
  autoral.
- Movimento segue `prefers-reduced-motion`; a hub e as seções não introduzem
  animação nova.

## 3. Gap do contrato resolvido

`LibraryQueryParams` continua exigindo um `kind`, mas a wire 1.20 criou o método
dedicado `library.recentAlbums`. O core decide elegibilidade, agrupa álbum salvo
com faixas curtidas do mesmo disco, calcula `added_at`, ordena e devolve as
faixas curtidas na ordem do disco. A UI só mapeia a entrada e localiza por id
quando precisa reabrir uma rota direta.

## 4. Fora de escopo

- Alterar `talune-protocol` ou `talune-core`.
- Outros tipos na grade de adições; o método novo é específico de álbuns.
- Faixas internas de playlist, métodos reais para Mixes e rádios, Vídeos,
  Compras, Salvar para depois e Baixados.
- Layout mobile da barra lateral.
- Template de imagem em `library.query`: o contrato não o devolve; a barra usa
  o molde local do esquema `talune-cover` e cai no placeholder sem `imageId`.
  Levar o molde no DTO segue como pendência de shell/contrato.

## 5. Testes

- `src/lib/navegacao.test.ts`: quatro itens da barra, ordem, rotas, ícones,
  contagens e atalhos da hub.
- `src/components/Sidebar.test.ts`: ausência de accordion e de "Ver mais
  opções", título como link para `/library`, seção de playlists com capa,
  placeholder, estado recolhido e acessibilidade.
- `src/routes/Library.test.ts`: hub sem slug, atalhos, contagens e página de
  coleção preservada.
- `src/routes/LibraryRecentes.test.ts`: uma grade de álbuns, selos, rotas por
  `albumSaved`, mapeamento para `Cartao` e estados honestos.
- `src/lib/recentesAlbum.test.ts`: ordem do core, paginação por offset, cache da
  entrada e recuperação por id em acesso direto.
- `src/routes/LibraryRecenteAlbum.test.ts`: somente `tracks` da entrada, origem
  tipada, cabeçalho pelo catálogo e corações.
- `src/lib/router/routes.test.ts`: `/library/recentes` e
  `/library/recentes/:albumId` antes de `/library/:colecao`.
- `src/lib/ipc/biblioteca.test.ts`: `libraryPlaylists` 1:1 com
  `library_query`.
- `src/lib/ipc/capas.test.ts`: molde local do esquema de capas.
- `src/lib/colecaoSync.test.ts`: single-flight, sem repetição após falha, Cancelar e `unauthorized` como convite.

## 6. Revisão 2026-11-10 (release/v1: loading eterno e auto-sync)

Relato do dono contra o app real: clicar em Coleção mostrava só loading
eterno. Achado: o `$effect` da hub relia `recentesAlbum.carregando` e
`entradas.length`, então qualquer falha (`unsupported_method` de engine
antigo, pipe fora, timeout) religava `carregarPrimeira` em loop — retry
infinito, esqueleto permanente e tempestade de IPC. O mesmo effect ainda
refazia os quatro `library_query` a cada conclusão.

Decisão:

- A hub prepara uma vez por visita (`onMount` + `$effect` com `untrack` só
  sobre o slug): se o sync está `desconhecido` ou `sincronizando`, aguarda
  `colecaoSync.garantir()` e só depois carrega recentes + carrosséis. Sem
  reler estado de carga no effect, sem retry automático.
- Retry só pelos botões por grupo (`carregarGrupoHub` segue com falha
  isolada, que já existia e continua).
- Enquanto sincroniza, banner com progresso e Cancelar; falha sem sessão com
  a hub vazia vira convite de login; falha com a hub vazia vira `Falha` com
  retry; hub sincronizada e vazia mostra `Coleção vazia` + convite para o
  Explorar, sem carrossel fantasma.
- `/library/recentes` segue o mesmo gatilho: sync antes da primeira carga,
  vazio honesto depois de sync ok e convite de login sem sessão.

## 7. Revisão 2026-11-10 (defeitos visuais e de ação)

Skills: `spec-driven-development`, `api-and-interface-design`,
`test-driven-development`. Lista do dono contra o app real; nove itens.

### 7.1 Imagens de artistas e capas de álbum (itens 1 e 2)

Causa única. `library.query` e `library.recentAlbums` devolvem `image_id` (o
core lê `cover_path` do SQLite, e a sincronização grava `picture` do artista e
`cover` do álbum), mas não devolvem o molde `images`. `Cartao`, `Trilho` e
`LinhaFaixa` só desenham `<img>` quando recebem `images`, e a Coleção nunca o
passou: `urlDaCapa(null, id, tamanho)` devolve `null` e caía no glifo. A
barra lateral e a Home já usavam `MOLDE_DE_CAPA_LOCAL`.

- `Trilho` ganha a propriedade `images` e a repassa ao `Cartao`.
- Hub, grade `/library/:colecao`, lista de Músicas e `/library/recentes` passam
  `MOLDE_DE_CAPA_LOCAL`. A URL é sempre `image/<tamanho>/<image_id>` do esquema
  local `talune-cover`: capa estática. `video_cover_id` e `urlDoVideoDaCapa`
  continuam só no `CabecalhoAlbum`.
- Artista sem imagem real mostra as iniciais (`iniciaisDe`, primeira e última
  palavra, maiúsculas), tokens de tipografia `--tl-type-heading-*`. Álbum,
  playlist e faixa sem imagem seguem com o glifo.

### 7.2 Tabela de Músicas (item 3)

`/library/faixas` usa `CabecalhoColunas` + `LinhaFaixa` em colunas, como as
playlists: capa e título, artista, duração, coração preenchido e reticências.
O coração vem de `saved` (o shell passa a expor `LibraryItem.saved`, que o core
já devolve como `true` em toda linha de `library.query`). As reticências abrem
o `MenuContexto` com Tocar, Ir para o álbum e Ir para o artista (desabilitados
com motivo quando o contrato não informa o id).

Gaps de contrato, registrados em vez de simulados:

1. **Álbum (nome) por faixa.** `library.query` não seleciona `album_title`
   (a coluna existe no SQLite desde a migração 8) e `CatalogItem` não tem
   campo para o título do álbum; só `album_id`. A coluna Álbum fica fora da
   tabela de Músicas (o cabeçalho e a linha aceitam `album={false}`).
2. **Data de adição.** `library.query` não seleciona `created_ms` e o item não
   tem `added_at`. Só `library.recentAlbums` devolve `added_at`, por álbum, o
   que não é a data da faixa. A coluna não existe em Músicas nem na lista de
   faixas de playlist própria: `catalog.playlist` também não traz a data de
   inclusão por faixa nem `library.query kind=playlists` a data de criação.
   Proposta ao dono do contrato: `album` (título) e `added_at` opcionais em
   `CatalogItem` de `library.query` (MINOR da wire), mais `added_at` por faixa
   em `catalog.playlist`.

### 7.3 Coração salva de verdade (item 4)

O ♥ já era só visual. Agora:

- Shell: `library_save` e `library_remove` (`src-tauri/src/commands/mod.rs`),
  1:1 com `library.save` e `library.remove` (`kind`, `id` aparados e não vazios;
  o core valida o tipo e responde `unauthorized` sem sessão ou
  `unsupported_method` sem biblioteca). DTO `LibrarySaveResult { kind, id,
  saved }`, fake atrás de `TALUNE_FAKE=1`, entrada em `commands.rs` e
  `allow-library-save`/`allow-library-remove` em `capabilities/main.json`. A
  capability do engine `library.write` é anunciada pelo core quando há
  sessão; o shell não a recalcula.
- UI: `Salvos` (`src/lib/salvos.svelte.ts`) guarda só a última resposta do
  core por `tipo:id`, ignora segundo clique enquanto há um pendente e expõe o
  erro. Sem otimismo e sem persistência. `LinhaFaixa` recebe
  `favorita={salvos.estado('track', id, item.saved)}` e `aoFavoritar`.
- Pill e barra compacta: `BotaoSalvarFaixa` salva ou remove a faixa atual. A
  faixa atual não traz `saved`, então o botão começa vazio e só passa a
  pressionado depois de uma resposta do core; salvar é idempotente. Para o
  estado inicial correto falta `saved` em `queue.track`/`track` (gap).
- As refs usam `add`/`remove` por tipo de endpoint; o cliente segue o
  contrato (`kind` + `id`), não as refs.

### 7.4 Ordens da Coleção (item 5)

A referência (tidalfast, `PageSort::choices`) oferece: Álbuns — adição, A–Z,
artista, lançamento; Artistas — adição, A–Z; Playlists — adição, atualizada,
A–Z; Mixes — adição, tipo, A–Z. O `library.query` aceita `added`,
`alphabetical`, `release` e `artist`. Implementado por tipo:

| Tipo | Ordens |
| --- | --- |
| Álbuns | Data de adição, A–Z, Artista, Lançamento |
| Artistas | Data de adição, A–Z |
| Playlists | Data de adição, A–Z |
| Faixas | Data de adição, A–Z, Artista |

Faixas não existe como prateleira na referência; entram as ordens que o core
aceita. Pendências de contrato, sem simulação na UI: **atualizada** (playlists),
**tipo de mix** (mixes) e **mais ouvido/tocado recentemente** (o `sort` não tem
esse valor). Trocar de coleção com uma ordem inexistente no novo tipo cai em
Data de adição.

### 7.5 Adições recentes e botão Atualizar (itens 6 e 8)

- O link "Ver todas as coleções" saiu de `/library/recentes`. O ver-mais do
  grupo na hub continua em `#/library/recentes`.
- "Atualizar" fica visível com `variante="secundario"` explícita (borda e
  superfície, sem preenchimento claro); um teste trava a variante.

### 7.6 Tocados recentemente na barra (item 7)

Seção abaixo do grupo Coleção e acima das Playlists (desde 2026-11-10; antes
ficava logo abaixo do Feed), só com sessão, alimentada por
`library_recents(7, 12)` (comando existente, SQLite local). `itensTocadosRecentemente`
filtra álbum, artista e playlist com id, tira repetidos e limita a 6; cada
linha mostra capa (molde local), título e o subtipo que o core manda
(`subtitle`, "Álbum", "Playlist"). Sem item ou sem sessão a seção some. Recolhida,
só a capa com nome acessível. Atualiza por `talune://library-recents-changed`.

### 7.7 Banco local e cache (item 9)

Confirmado por leitura do core:

- `library.query` e `library.recentAlbums` leem a tabela `favorites` e
  `library.recents` lê `recent_origins`, todas no SQLite local; nenhuma bate na
  rede. Só `library.sync` fala com o TIDAL.
- `image.get` lê o cache de disco (`ImageCache::read`) antes da rede; o esquema
  `talune-cover` serve dali.

O defeito estava no cliente: hub, listagem e recentes aguardavam
`colecaoSync.garantir()` antes de consultar, então toda abertura esperava a
rede mesmo com o banco cheio. Agora a primeira consulta é local e imediata; o
sync de abertura (uma vez por sessão do app) roda depois e, se terminou, recarrega
mantendo o que já está na tela (`carregarPrimeira(true)`). Falha do recarregamento
com itens locais não troca a tela por erro. Com o banco vazio o esqueleto e o
progresso continuam até o sync acabar.

### 7.8 Testes

`iniciais.test.ts`, `Cartao.test.ts`, `Trilho.test.ts`, `salvos.test.ts`,
`colecaoMenu.test.ts`, `CabecalhoColunas.test.ts`, `LinhaFaixa.test.ts`,
`Library.test.ts`, `LibraryRecentes.test.ts`, `recentesAlbum.test.ts`,
`recentes.test.ts`, `biblioteca.test.ts`, `Sidebar.test.ts`,
`BotaoSalvarFaixa.test.ts`, `PlayerBar.test.ts`, `PlayerPill.test.ts`,
`App.test.ts` e, no shell, `library_write_params_*`,
`library_page_carries_the_saved_flag_from_the_core`,
`library_save_result_maps_the_wire_result` e `fake_library_save_result_*`.

### 7.9 Capas da biblioteca na barra (2026-11-10, release/v1)

Relato do dono contra o app real: playlists sem imagem e sidebar sem imagem
de nada. Achado lendo o core: `library.query` e `library.recents` devolvem
`imageId` na forma crua do TIDAL, com traço (`cover`, `squareImage` e
`picture` vão crus para o `cover_path` do SQLite — sem a normalização
traço-para-barra que o catálogo faz em `image_id_with_ratio`). O esquema
`talune-cover` (`interpretar`, em `src-tauri/src/capas.rs`, e o
`ImageService::get` no engine) só aceita ticket `t:` ou id com barras, então
todo pedido com traço caía em 400 — com `imageId` presente, mas sem imagem.
O molde não mudou: segue `MOLDE_DE_CAPA_LOCAL`, que já resolve ticket e id
com barras.

Decisão original (cliente; a normalização dona migrou para o core na revisão
abaixo):

- `urlDaCapa` e `urlDoVideoDaCapa` toleram traço virando barra na fronteira,
  sem montar regra de negócio. Vale para playlists, recentes, hub e listagem
  da Coleção, que passam pelo mesmo molde.
- `linhaPlaylist` e `linhaRecente` desenham o glifo do tipo sob a imagem:
  com falha de carga o `img` some (`data-capa-falhou`) e o glifo aparece —
  sem imagem real, placeholder/iniciais, nunca quebrado.
- "Tocados recentemente" fica abaixo do grupo Coleção e acima das Playlists
  (atualiza a seção 7.6).

Revisão 2026-11-10 (review da release/v1) — exceção explícita: a normalização
traço→barra é do core. `cover_image_id` em `talune-library` normaliza o cru do
`cover_path`, valida id público por `image_limits::is_template_id` e preserva o
ticket opaco `t:` por `image_limits::is_ticket`; `library.query`,
`library.search` e `library.recentAlbums` já entregam `imageId` no molde do
contrato, enquanto `library.recents` devolve o `image_id` gravado na origem. O
`replace` de traço em `src/lib/ipc/capas.ts` cobre só esse caso de fronteira
(id legado ou cru que chegue fora do molde) — não é regra de negócio, não
valida nada e não deve ser replicado em outro ponto da UI; a tela exibe o id
que o core devolve.

### 7.10 Tocados recentemente atualiza com o play (2026-11-10)

Relato do dono: a lista só aparecia depois de 30 s e não se atualizava
sozinha. A assinatura de `talune://library-recents-changed` já existia; o que
atrasava era o core, que só avisava ao fim de uma execução contada. O core
passou a tocar a origem e publicar o evento no `track.started` (spec
`recents-by-origin` §14 no `talune-core`), sem contar play.

- `src/lib/tocadosRecentemente.svelte.ts` guarda a lista e a assinatura:
  `iniciar()` lê `library_recents(7, 12)` e assina o evento; cada evento refaz
  a leitura; `parar()` esvazia, desfaz a assinatura e invalida leituras em voo.
- O `App.svelte` chama `iniciar()` com sessão e `parar()` sem sessão ou ao
  desmontar. A ordem e o recorte de 6 itens continuam do core e de
  `itensTocadosRecentemente`; a UI não conta nem ordena.
- Resposta fora de ordem não sobrescreve a mais nova; leitura que falha deixa a
  lista como estava.
- Testes: `tocadosRecentemente.test.ts` (comportamento) e o teste de fonte em
  `App.test.ts`.

### 7.11 Reserva da barra de rolagem (2026-11-11, release/v1)

Relato do dono: no macOS a barra de rolagem dos asides da sidebar (Coleção,
Playlists, Tocados recentes) tampava o conteúdo. O único elemento com
overflow é a `.navegacao` (testado: `.trilho` não rola, cabeçalho e ajustes
ficam fixos), que já carregava `scrollbar-gutter: stable` — ignorado pelo
WebKit do WKWebView, onde a barra overlay flutua por cima do conteúdo.

- `scrollbar-gutter: stable` liga só com overflow, via `data-rolagem` medido
  no elemento (`scrollHeight > clientHeight`, com `ResizeObserver` e
  releitura a cada mudança de sessão, listas ou recolhimento).
- Onde não há `scrollbar-gutter`, `padding-inline-end` de `var(--tl-space-sm)`
  (a largura da barra WebKit global de `base.css`) compensa, também só com
overflow: sem rolagem não há gutter nem padding morto.
- Sem barra desenhada no componente (finura e cor continuam globais, com
  tokens) e sem transição em scroll. A fila não muda.
- Testes tripwire em `Sidebar.test.ts`.

### 7.12 Selo e data das adições recentes (2026-11-11, release/v1)

Skills: `svelte-core-bestpractices`, `svelte5-best-practices`,
`test-driven-development`. Continuação da seção "Adições recentes"
(que ainda diz "selo discreto").

A grade de `/library/recentes` mostrava só um parágrafo neutro com o texto do
core ("Álbum salvo" ou "N faixas curtidas"), sem dizer quando o álbum entrou
na coleção e sem diferenciar visualmente os dois estados. A rota parcial
`/library/recentes/:albumId` não dizia quantas das faixas do álbum foram
curtidas.

Decisão:

- A grade continua única, na ordem do core, com o `Cartao` intacto e a página
  sem título visível (`h1` só para leitor de tela). A UI não ordena, não agrupa
  e não filtra as entradas.
- O selo vira pílula sob o cartão, com duas variantes no atributo
  `data-selo`:
  - `salvo`: neutra, com superfície e borda;
  - `curtidas`: accent, no molde do `.selo-novo` do Feed, mas estática (sem
    posicionamento absoluto sobre a capa).
- Os textos do selo não mudam: "Álbum salvo", "1 faixa curtida" e
  "N faixas curtidas". O texto vem de `rotuloDoAlbumRecente`, que segue
  usando `albumSaved` e a contagem de `tracks` da entrada.
- Segunda linha: "Adicionado em 9 de nov. de 2025", dentro de `<time
  datetime>`. O texto é pt-BR via `Intl` (dia, mês curto e ano) no fuso local;
  o atributo `datetime` leva o ISO de `addedAt`. A data vem de `addedAt` da
  entrada, sem data relativa e sem valor inventado.
- Rota parcial: uma linha acima de `.lista-faixas` com "N de M faixas
  curtidas", onde N é a contagem de faixas da entrada e M é o `itemCount` do
  catálogo (`catalog_album`). Sem `itemCount` no catálogo, a linha cai para
  "N faixas curtidas" ou "1 faixa curtida". A UI não deduz faixas de álbum
  salvo.
- Vazio honesto: título "Nenhum álbum recente" e corpo "Você ainda não salvou
  álbuns nem curtiu faixas. O que você salvar aparece aqui. Artistas seguidos
  ficam em Coleção › Artistas.".
- Sem selo de "Artista seguido": não há dado de artista seguido na entrada, e
  a UI não simula.
- Estilo só com tokens `--tl-*`. `LinhaFaixa`, `CabecalhoAlbum` e `Vazio` da
  rota parcial ficam intactos.
- Testes: `LibraryRecentes.test.ts` (data em pt-BR por regex, selo, `<time
  datetime>`, `data-selo`, e a fonte sem `.sort(`/`.filter(` sobre as
  entradas) e `LibraryRecenteAlbum.test.ts` ("2 de 12 faixas curtidas",
  "1 faixa curtida" e o fallback sem `itemCount`).

**Revisado em 2026-11-11:** a regra "a UI não ordena, não agrupa e não filtra"
e fica superada por
[`2026-11-11-recentes-tocavel.md`](2026-11-11-recentes-tocavel.md): o core
ordena por `sort` em `library.recentAlbums` e a UI agrupa por período e filtra
por chip, sem reordenar item dentro do grupo. Selo, data e rota parcial
continuam valendo.

## 8. Revisão 2026-11-16 (play uniforme, título visível, selo em tint)

- Hub: todos os cinco carrosséis oferecem play por cartão, pela regra de tipo em
  [`2026-11-16-play-uniforme-na-hub.md`](2026-11-16-play-uniforme-na-hub.md). A
  frase "Músicas toca a fila…" do §2 deixa de ser exceção e vira um caso da regra.
- `/library/recentes`: o `h1` passa a visível no padrão `.titulo-colecao` com a
  contagem (`rotuloTotal`), como as listagens da Coleção. O `data-focus-key` não muda.
- Selo `curtidas`: fundo `--tl-color-accent-tint` com contorno em `color-mix` do
  accent, texto `--tl-color-accent`; tipografia e gap alinhados ao cartão
  (`caption-size`, `space-sm`). O `salvo` neutro continua.
- Erros de fila da grade saem do dicionário (chaves `comum.fila-montagem-vazia` e
  `comum.fila-montagem-falha`, mais `falha.engine`), sem texto hardcoded.
