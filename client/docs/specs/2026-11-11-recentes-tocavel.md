# Spec — Adições recentes tocável

Data: 2026-11-11. Repo: `talune-client`. Wire: 1.24 (escopo em `play`) e
`library.recentAlbums` com `sort`. Depende de
[`shuffle-context`](../../../talune-core/docs/specs/2026-11-11-shuffle-por-contexto.md).

Substitui o grupo **G2** de `2026-11-11-escopo-do-shuffle.md` §9: a grade de
Recentes deixa de ser só listagem. Continua sem botão de fila no cabeçalho —
o que entra é ação por cartão.

## 1. Problema

A grade atual (`routes/LibraryRecentes.svelte`) só abre. Para ouvir um álbum
recente a pessoa precisa abrir o cartão, esperar o detalhe e então tocar. Para
álbum salvo o cartão leva ao catálogo; para álbum com faixas curtidas leva a
uma rota interna. Nenhum caminho oferece tocar ou embaralhar direto.

## 2. Comportamento

Cada cartão ganha ações no hover e no foco, e todas também no menu `⋯`:

| Ação | Álbum salvo | Álbum só com curtidas |
| --- | --- | --- |
| Tocar | `play` com `scope {kind:"albums", container:<id>}`, `shuffle:false` | `play` com `tracks` das curtidas, `shuffle:false` |
| Embaralhar | `play` com o mesmo escopo, `shuffle:true` | `play` com `tracks` das curtidas, `shuffle:true` |
| Abrir | `/detail/<id>?tipo=album` | `/library/recentes/<id>` |
| Ir ao artista | só com `artistId` | só com `artistId` |

Regras:

- A UI não sorteia nem reordena. O core resolve e devolve a ordem.
- Álbum salvo usa o catálogo (todas as faixas). Álbum só com curtidas usa
  exatamente as faixas do `entry.tracks` (nunca puxa faixa não curtida).
- Base vazia não chama o tocador; o botão fica desabilitado com `title`.
- Enquanto a fila prepara, o botão mostra estado ocupado e não dispara duas
  vezes.
- Sem sessão ou engine fora: erro genérico da tela, sem inventar fila.

## 3. Agrupamento e ordenação

- A grade agrupa por período de `addedAt`: **Hoje**, **Ontem**, **Últimos 7
  dias**, **Este mês**, **Anterior**. Agrupar é exibição; a ordem dentro do
  grupo continua a do core.
- Menu de ordenação no cabeçalho: **Adicionado** (padrão), **Título**,
  **Artista**. O cliente envia `sort` em `library.recentAlbums`; o core ordena.
- O agrupamento por período só vale com `sort = added`; com título ou artista
  a lista é contínua.

## 4. Filtros

Chips acima da grade, sem chamada nova:

| Chip | Filtro local |
| --- | --- |
| Tudo | todos os itens |
| Álbuns salvos | `albumSaved === true` |
| Faixas curtidas | `albumSaved === false` |

- O chip ativo fica em `aria-pressed`; a contagem sai dos itens já carregados,
  nunca de um número inventado.
- Filtro com zero resultado mostra vazio com ação "Limpar filtro".
- O filtro não muda a paginação do core; ao rolar, a base continua a mesma.

## 5. Cartão

- Capa, título, artista, selo (`Álbum salvo` ou `N faixas curtidas`) e data
  relativa ("Adicionado há 3 dias") com `time datetime` absoluto.
- `play` é a ação primária; `embaralhar` é secundária; `⋯` abre menu com tudo,
  incluindo abrir e ir ao artista.
- Foco por teclado: `Tab` alcança os três; `Enter`/`Space` acionam; o menu
  devolve o foco ao gatilho ao fechar.
- Nada de ação só no hover: o menu cobre teclado e toque.
- O cartão inteiro continua abrindo o álbum por clique/Enter.

## 6. Contrato

Aditivo em `library.recentAlbums`:

```
params: { limit?: u32, offset?: u32, sort?: "added" | "title" | "artist" }
```

- `sort` ausente = `added` (comportamento atual).
- `title` e `artist` usam `COLLATE NOCASE` e desempate por id, como
  `order_clause` da biblioteca.
- Nada mais muda: `albumSaved`, `addedAt` e `tracks` continuam iguais.

## 7. Estados

- Carregando: esqueleto de grade com o mesmo número de cartões da página.
- Erro: `Falha` com "Tentar de novo", sem esvaziar a lista carregada.
- Vazio: `Vazio` com o texto atual e link para Explorar.
- Sincronizando: faixa de status com "Cancelar", como hoje.
- Falha de fila: mensagem no topo da grade, sem bloquear os cartões.

## 8. Testes

- Cartão salvo chama `play` com `scope.container` e `shuffle` correto.
- Cartão só-curtidas envia exatamente os ids de `entry.tracks`.
- Embaralhar não chama `Math.random` nem `.sort(` no caminho da fila.
- Sem ids, botão desabilitado e tocador não é chamado.
- Duas chamadas seguidas não montam duas filas.
- Agrupamento por período com datas fixas (hoje, ontem, 3 dias, 40 dias).
- `sort` muda a chamada ao core e desliga o agrupamento.
- Chips filtram sem nova chamada e mantêm `aria-pressed`.
- Teclado alcança tocar, embaralhar e menu.

## 9. Fora desta escopo

- Botão de fila no cabeçalho da página.
- Reproduzir a partir do histórico.
- Remover item da grade.
- Atualização ao vivo por `library.recentsChanged`.

## 10. Fatiado em 2026-11-14 (tocar e embaralhar por cartão, caminho explícito)

A ação por cartão entrou nesta fatia, pelo caminho explícito da spec de
escopo (`2026-11-11-escopo-do-shuffle.md` §3), porque o shell ainda não
expõe `play` com `scope` nem `queue.shuffle` com `scope` (comando Tauri
ausente em `src-tauri`, fora do escopo do cliente):

- **Tocar** (`ordem`): álbum salvo busca `catalogAlbum` (busca de dado, a
  ordem fica no core) e envia os ids da seção de faixas por `tocarLista` do
  índice 0; álbum só com curtidas envia exatamente os ids de `entry.tracks`.
- **Embaralhar** (`aleatorio`): mesma base, por `tocarEmbaralhado`. Sem
  `Math.random` e sem `.sort(` no caminho da fila, travado em
  `colecaoTocar.test.ts`, `LibraryRecentes.test.ts` e
  `LibraryRecenteAlbum.test.ts`.
- Origem da fila: `{ kind: 'album', title, itemType: 'album', itemId }`
  (`origemDaEntradaRecente`); título gravado como id pelo core não vira
  rótulo da origem (cai em "Título indisponível", §5 do gap abaixo).
- Base vazia não chama o tocador: cartão só com curtidas e sem faixas fica
  desabilitado; álbum salvo sem faixas no detalhe devolve `false` e a grade
  mostra `Não há faixas para montar a fila.` (sem esvaziar a grade).
- Cartão ocupado mostra o play desabilitado com `aria-busy` (prop `ocupado` no
  kit `Cartao`) e ignora segunda chamada. O botão primário sob o cartão saiu em
  2026-11-16 (fora do UI kit); o play vive no hover da capa e o estado ocupado
  aparece nele (revisão 2026-11-16 §11).
- Desvio visual assumido: as ações ficam numa linha sob o selo e a data, não
  flutuando sobre a capa; o desenho flutuante do §5 fica para a fatia de
  UX/UI (`2026-11-11-uxui-da-biblioteca.md`).
- Ainda nesta fatia: agrupamento por período, chips, menu de ordenação e o
  menu `⋯` do cartão continuam pendentes (§3, §4 e §5).

## 11. Revisão 2026-11-16 (sem botão sob o cartão)

- O botão primário "Tocar" sob cada cartão saiu: não faz parte do UI kit. O
  gesto de play é o hover/foco da capa (`aoTocar` no `Cartao`); base vazia não
  chama o tocador e a grade explica via `erroFila` em vez de botão desabilitado.
- `ocupado` desabilita o play do cartão com `aria-busy` e opacidade de token
  (`--tl-opacity-disabled`); o guard em `ouvir` permanece.
- Erros de fila usam `mensagemFilaVazia`/`mensagemDeFila` (`comum.*` + `falha.engine`).
- Selo: álbum salvo **e** com faixas curtidas mostra os dois selos (antes o
  salvamento escondia a contagem). O core passou a devolver `tracks` também
  para álbum salvo (`recent_albums.rs`).

## 12. Gap de contrato do rótulo

O bug "faixa recém-adicionada aparece com o id no lugar do título" nasce no
core: `talune-core/crates/talune-library/src/lib.rs` (`mark_saved`) grava
`title = entity_id` no `library.save` e o título real só chega no sync
seguinte. Enquanto o core não resolver o título no ato do save (ou marcar
para backfill), o cliente exibe "Título indisponível" quando o título é
vazio ou igual ao id (`src/lib/rotulo.ts`), sem inferir campo e sem
inventar nome — mesmo padrão do "Título indisponível" da `FaixaAtual`.
Aplicado na Coleção (lista de Músicas, grade e menu de contexto), na hub
(`itemDaBiblioteca`) e nos recentes (`itemDoRecente`, cartão e
`/library/recentes/:albumId`).
