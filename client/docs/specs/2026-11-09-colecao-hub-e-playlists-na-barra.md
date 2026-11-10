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
