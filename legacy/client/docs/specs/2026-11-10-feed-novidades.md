# Feed de novidades

Data: 2026-11-10. Repo: `talune-client`. Wire: `talune-protocol` 1.22
(crate 0.20.0).

Base: `../../talune-protocol/docs/specs/2026-11-10-v1-22.md` e
`../../talune-core/docs/specs/2026-11-10-feed-por-atividade.md`.

## 1. Contexto

A rota `/feed` era um placeholder. O produto tem duas fronteiras de descoberta:
o Explorar mostra o catálogo que o usuário ainda não conhece; o Feed mostra só
o que mudou em quem ele já segue — álbuns, singles, EPs e mixes novos. A wire
1.22 acrescenta `collection.feed`, que devolve as atividades já normalizadas
com data, selo de visto e total de não vistos.

## 2. Decisão

### Shell

- Comando `collection_feed`, 1:1 com `collection.feed`. Parâmetro `limit?`
  (1 a 100, padrão 20 no core); o cliente pede 50. A rota não pagina: a origem
  não expõe cursor.
- Resultado `CollectionFeedPage { entries, unseenTotal, images }`; cada entrada
  `{ occurredAt, seen, item }` com `item` no DTO `CatalogDetailItem` que as
  telas de detalhe já usam. O `hello` não muda: a negociação confere só o
  `major`, e o `minor` 22 chega no `ProtocolVersion::CURRENT` do pin 0.20.0.
- Modo fake devolve a forma da fixture: um single não visto e um mix visto,
  `unseenTotal: 1`, molde de imagem quadrado.
- Permissão `allow-collection-feed` na capability, na mesma posição de
  `COMMANDS`.

### UI

- `/feed` deixa de ser placeholder. Sem título nem subtítulo visíveis: o `h1`
  "Feed" fica só para leitor de tela, com `data-focus-key="route-feed"`, como nas
  demais páginas do shell. A contagem de não vistos é anunciada em `aria-live`
  só para leitor de tela, e o link para `/explore` fica no rodapé.
- Grupos por mês na ordem fixa `Este mês`, `Mês passado`, `Anteriores`, cada um
  com um `Trilho` de cartões `Cartao` de álbum ou playlist. O agrupamento é de
  tela e parte da data `YYYY-MM-DD` do core; data inválida cai em "Anteriores"
  sem quebrar a página. Grupo vazio não aparece.
- Cada entrada não vista tem o selo "Novo" sobre a capa; o total anunciado
  vem de `unseenTotal`, não da contagem da página. Os títulos dos grupos
  (`Este mês`, `Mês passado`, `Anteriores`) são headings de seção e continuam
  visíveis.
- Abrir usa o detalhe existente: álbum/single/EP vão para
  `#/detail/<id>?tipo=album`; mix vai para `?tipo=playlist`. Tocar busca as
  faixas por `catalogAlbum`/`catalogPlaylist` e usa a fila existente com origem
  tipada; faixa (se o contrato passar a emitir) usa `queueTrack` + `queuePlay`.
  Falha cai no detalhe.
- Sem sessão ou `unauthorized`: convite de login com link `#/auth`, nunca erro
  vermelho. Estados `Esqueleto` (grade), `Falha` (erro com retry, offline só no
  `engine_unavailable` do contrato) e `Vazio` (lista vazia não é erro).
- Capas pelo `urlDaCapa` com o molde `images` do resultado; ticket `t:` do mix
  passa pelo esquema local `talune-cover`.

### Mock do navegador

- `ENTRADAS_FEED` em `src/lib/ipc/navegador/dados.ts`, com datas relativas ao
  mês atual para exercitar os três grupos, e `collection_feed` em
  `respostas.ts` no formato do contrato.

## 3. Testes

- `engine.rs`: params só com o presente, recusa de limite fora do contrato,
  mapeamento de entradas em ordem com `unseenTotal`, recusa de resultado fora
  do contrato e fake na forma da fixture.
- `feed.test.ts`: wrapper 1:1 e default nulo.
- `respostas.test.ts`: feed no formato do contrato, datas válidas, selo e total.
- `Feed.test.ts`: corte de data, grupos tolerantes com virada de ano, ordem do
  core, grupo vazio omitido, rotas de álbum/mix/faixa, `unauthorized` como
  convite, total de não vistos, `h1` só para leitor de tela sem sobretítulo
  nem chamada, contagem só para leitor de tela, fonte com
  `collectionFeed`/estados e sem HTML cru.

## 4. Fora de escopo

- Paginação ou "carregar mais": o contrato não tem cursor.
- Marcar como visto: sem método no contrato.
- Recomendação fora de quem o usuário segue: continua no Explorar.
- Notificações e push.
