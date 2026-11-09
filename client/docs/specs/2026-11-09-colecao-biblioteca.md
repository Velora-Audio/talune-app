# Coleção real na biblioteca

Data: 2026-11-09. Repo: `talune-client`. Wire: `talune-protocol` v1.8+ (aditiva).

## 1. Objetivo

A Coleção deixa de ser um placeholder e lista a biblioteca real do usuário pelo
contrato existente. A UI envia intenção e exibe o que o core devolve; não
consulta API, não infere campo e não simula item.

## 2. Shell

Comandos novos, cada um 1:1 com um método do wire:

| Comando | Wire | Parâmetros | Resultado |
| --- | --- | --- | --- |
| `library_query` | `library.query` | `kind`, `limit?`, `offset?`, `sort?` | `LibraryPage { items, total }` |
| `library_stats` | `library.stats` | nenhum | `LibraryStats` |
| `library_sync` | `library.sync` | `mode?` (padrão `full`) | `LibrarySync` |

- `library_query` repassa `kind` obrigatório; `limit`, `offset` e `sort` só
  entram no `params` quando presentes. O core valida faixa e degradação de
  `sort`.
- `LibraryItem` leva `type`, `id`, `title`, `subtitle`, `imageId`, `durationMs`,
  `explicit`, `quality`, `qualityTier`, `releaseDate`, `itemCount`,
  `trackNumber`, `volumeNumber`, `artistId`, `albumId`, `description` e
  `videoCoverId`. Nenhum campo de token, URL assinada ou segredo.
- `LibraryStats` leva `tracks`, `albums`, `artists`, `playlists`, `downloads` e
  `history`. `LibrarySync` leva as quatro contagens devolvidas pelo sync.
- `queue_play_list` recebe o `QueueSource` tipado (`kind`, `title`, `itemType`,
  `itemId`) e o repassa como `source` do `play`.
- Permissões `allow-library-query`, `allow-library-stats` e
  `allow-library-sync` na capability da janela, na mesma ordem de `COMMANDS`.
- O fake do shell responde às três intenções com o catálogo fake já existente,
  apenas para desenvolvimento local.

## 3. UI

Sob "Coleção" na sidebar, na ordem pedida pelo dono:

1. Mixes e rádios (`bx-radio`)
2. Playlists (`bx-list-music`)
3. Álbuns (`bx-album-covers`)
4. Faixas (`bx-music`)
5. Vídeos (`bx-movie-play`)
6. Artistas (`bx-microphone-alt-2`)
7. Compras (`bx-shopping-bag-alt`)
8. Salvar para depois (`bx-bookmark-alt`)
9. Baixados (`bx-arrow-to-bottom`)

Os nove itens continuam na mesma lista da sidebar, sem accordion. O padrão
mostra Mixes e rádios, Playlists, Álbuns e Faixas. As outras cinco áreas ficam
num grupo próprio atrás do botão "Ver mais opções", que alterna para
"Ver menos". O botão usa `aria-expanded` e `aria-controls`, mantém foco visível
e vira só ícone com `aria-label` quando a barra está recolhida.

- A expansão é preferência local de aparência (ADR 0005) e fica em
  `localStorage`, na chave `talune.colecao-expandida`, com o mesmo padrão de
  `src/lib/barraLateral.svelte.ts`.
- Rota ativa numa das cinco áreas ocultas abre o grupo sozinha para mostrar o
  item com `aria-current="page"`, sem gravar a preferência. A próxima navegação
  volta ao estado gravado.
- Recolhida, a barra mantém o comportamento atual dos itens; o botão só perde o
  rótulo visual.
- As contagens de `library_stats` continuam nos itens que já as tinham.

Rotas em `/library/:colecao`. Álbuns, Artistas, Faixas e Playlists usam o
contrato:

| Área | `kind` | Modo |
| --- | --- | --- |
| Álbuns | `albums` | grade de cartões |
| Artistas | `artists` | grade de cartões, perfis seguidos |
| Faixas | `tracks` | lista de faixas |
| Playlists | `playlists` | grade de cartões |

- Paginação incremental por `offset`: primeira página com `limit: 50`,
  `offset: 0`; "Carregar mais" pede `offset = itens.length` e para quando
  `itens.length >= total`.
- Ordenação pelo `sort` do contrato: `added`, `alphabetical`, `release` e
  `artist`.
- Estados: carregando, erro com "Tentar de novo", vazio com convite para
  sincronizar e lista carregada. O total exibido é o `total` do contrato.
- "Sincronizar" chama `library_sync('full')` e mostra as contagens devolvidas.
  Depois recarrega a página atual.
- Tocar faixa da Coleção envia
  `source { kind: "library", title: "Músicas" }` no `play`, via
  `queue_play_list`.
- Contagens da sidebar vêm de `library_stats`, por `kind` e por `downloads`.
- O grupo de áreas ocultas tem teste de ordem, padrão visível, expandir e
  recolher, persistência, abertura automática pela rota ativa e atributos ARIA.

## 4. Em construção

Mixes e rádios, Vídeos, Compras, Salvar para depois e Baixados não têm método no
contrato da biblioteca. Cada um renderiza "Em construção" com o motivo, sem
dado simulado e sem controle que não envia intenção.

## 5. Fora desta entrega

- Template de imagem em `library.query`: o contrato não o carrega, então a
  Coleção mostra o espaço de capa sem inventar URL.
- Aba de favoritos: `library.query` aceita `favorites`, mas o menu do dono não
  pede uma rota separada.
- Faixas internas de playlist: não existe tabela local por playlist.
- Filtros por download, qualidade e rótulo: o contrato ainda não os aceita em
  `library.query`.
