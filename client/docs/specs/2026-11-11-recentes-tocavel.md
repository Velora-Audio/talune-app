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
