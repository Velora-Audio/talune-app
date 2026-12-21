# Histórico completo, Recentes 5+1, origem na pill e capas dos Recentes

Data: 2026-11-11. Repo: `talune-client` (branch `release/v1`). Wire: 1.23.
Base: `2026-11-09-recents-by-origin.md` (core), `2026-11-09-colecao-hub-e-playlists-na-barra.md`
(seção 7.6, 7.9 e 7.10), `2026-11-08-origem-da-fila-na-barra.md` e
`2026-11-09-player-pill.md`. Skills: `spec-driven-development`, `ux-design`.

## 1. Capas dos Recentes sem imagem

Causa, em duas camadas (a segunda foi lida no código e provada por teste de
integração com servidor local; não foi observada com o app rodando):

1. Cliente (já corrigida em 7.9): `urlDaCapa` normaliza traço para barra, então
   um `imageId` cru com traço chega ao esquema `talune-cover` em forma válida.
2. Core (esta entrega): `library.recents` só tinha `image_id` se o evento
   `track.started` o trouxesse, e ele vinha sempre sem `title`, `artist`,
   `album`, `image_id` e `duration_ms`. O `Player` só preenche esses campos
   com um `TrackMetadata` instalado, e nenhum composition root instalava um.
   Resultado: `recent_origins.image_id` ficava `NULL` e o cliente recebia item
   sem `imageId`, por mais correto que fosse o molde.

O mesmo elo afeta o histórico: `play_history` gravava `title` nulo e
`library.history` descarta linha sem título (`h.title IS NOT NULL`), então o
histórico da fila e a página nova ficariam vazios no app real, e o
`library.history` não tinha artista, álbum nem capa para devolver.

Correção no core (`talune-engine-dispatch`): ao observar um `track.started`
sem título e sem `image_id`, o `Dispatcher` busca `track` no TIDAL em
segundo plano (timeout de 5 s), completa o `StartedPlay` com o que faltar e
refaz o `touch` do agregado de Recentes, publicando
`library.recentsChanged`. Falha, timeout ou ausência de runtime deixam o
comportamento anterior (item sem capa). O histórico ganha título, artista,
álbum, capa e duração na gravação do fim da execução.

Cliente: sem `imageId`, a linha cai no placeholder, nunca imagem quebrada.
Álbum e playlist mostram o glifo do tipo; artista mostra as iniciais
(`iniciaisDe`), como a Coleção. Com imagem que falha ao carregar, o placeholder
fica sob a capa e aparece no lugar dela (`img[data-capa-falhou]`).

Limites: a capa de Recentes continua sendo a da faixa que iniciou o item
(snapshot do core), não a do álbum, artista ou playlist de origem; para
playlist e artista isso é a capa de uma faixa. Capa da origem exige
`image_id` no `QueueSource` (gap de contrato, seção 5). Linhas gravadas antes
da correção seguem sem capa até serem tocadas de novo.

## 2. Origem na pill

A linha de origem (`♪ Músicas`, `♪ Busca`, `◉ <título>` e as variantes de
`QueueSource`) vem de `linhaDaOrigem`/`destinoDaOrigem`
(`src/lib/tocador/origem.ts`) e é desenhada por `FaixaAtual`. A barra já usava
esse componente; a pill o usa com `lcd` e passava `origem`, mas o componente
suprimia a linha em modo LCD. A supressão saiu: pill e barra compartilham o
mesmo componente e a mesma lógica, sem duplicação. No LCD a linha vem abaixo de
"artista — álbum", com reticências e `title`; sem `source` do core, sem faixa
ou com origem sem título, não desenha. Em largura estreita a linha é cortada
por reticências como o resto do LCD.

## 3. Recentes 5+1

A seção "Tocados recentemente" mostra até 5 itens de `library_recents`
(`LIMITE_TOCADOS_NA_BARRA = 5`, sem repetição) e, como sexto lugar, o link
"Ver histórico completo" para `/library/historico` (`ROTA_HISTORICO_COMPLETO`),
com o glifo `recentes`, `aria-current` na rota e, recolhida, nome acessível e
`title`. Some junto com a seção (sem sessão ou sem itens).

## 4. Página `/library/historico`

Rota declarada antes de `/library/:colecao`. `h1` invisível ("Histórico",
`data-focus-key="route-library-historico"`), sem título nem descrição visíveis.
Lê `library_history` (comando já exposto 1:1 com `library.history`, wire 1.20,
`allow-library-history`) com `limit: 50` e continua por `next_cursor` opaco no
botão "Carregar mais". Estados: `Esqueleto` (lista), `Falha` com "Tentar de
novo" (na primeira página ou ao carregar mais, sem esvaziar a lista) e `Vazio`.
Mock do navegador: `HISTORICO` com álbum em sequência, faixa solta e dois dias.

Desenho de exibição (decisão registrada aqui; a UI só agrupa, não infere):

- Dia: `playedAt` no fuso local vira `AAAA-MM-DD`; cada dia é uma seção com
  `h2` e `<time datetime>` ("segunda-feira, 9 de novembro de 2026"). A ordem
  é a do core (mais nova primeiro) e a UI nunca reordena.
- Álbum: duas ou mais execuções vizinhas, no mesmo dia, com o mesmo `albumId`
  do core viram um bloco com cabeçalho (capa, título do álbum, link para o
  detalhe) e as faixas daquelas execuções, uma linha por execução, na ordem do
  core. Execução isolada de um álbum é linha simples.
- Linha: capa (ou iniciais), título (link para o álbum com `?faixa=` quando há
  `albumId`), artista, hora (`HH:mm`) e duração. Faixa sem `albumId` é linha
  simples, sem destino inventado.
- Paginação: o agrupamento é recalculado sobre a lista acumulada, então um
  bloco cortado entre duas páginas se junta quando a próxima chega.
  Execuções repetidas entre páginas são descartadas por `playId`.
- Playlists e mixes: o histórico não diz de que origem veio a execução; elas
  aparecem como linhas simples e, quando a faixa está salva, podem herdar o
  `albumId` da faixa e agrupar por álbum se vierem em sequência.

## 5. Gaps de contrato (nada disso é inferido no cliente)

1. Critério "álbum ouvido inteiro ou ~50%": exige o total de faixas do álbum
   (ou a cobertura calculada) em `library.history`. Hoje vale "2 ou mais
   execuções seguidas do mesmo álbum" (`MINIMO_EXECUCOES_POR_ALBUM`).
2. Origem da execução (`kind`, `item_type`, `item_id`, `title`) em
   `HistoryEntry`: o core grava `origin_*` em `play_history` mas não devolve.
   Com ela, álbum, playlist e mix seriam separados sem heurística.
3. `image_id` da origem em `QueueSource` e em `RecentsEntry` (capa do álbum,
   artista ou playlist em vez da capa da faixa).
4. `owner` de `RecentsEntry` existe no protocolo e o shell ainda não o repassa.

## 6. Fora de escopo

Reproduzir a partir do histórico, remover execuções, filtro e busca no
histórico, atualização ao vivo da página por `library.historyChanged` (a
página relê ao abrir) e cabeçalho com "Hoje"/"Ontem".

## 7. Testes

Cliente: `src/lib/ipc/historico.test.ts` (agrupamento), `src/lib/historicoCompleto.test.ts`
(estado e cursor), `src/routes/LibraryHistorico.test.ts` (página e estados),
`Sidebar.test.ts`, `recentes.test.ts`, `routes.test.ts`, `respostas.test.ts`
(mock), `FaixaAtual.test.ts` e `PlayerPill.test.ts`. Core: quatro testes em
`crates/talune-engine-dispatch/tests/dispatch.rs`, com servidor HTTP local e
banco temporário.
