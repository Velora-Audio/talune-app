# Semântica de escopo do shuffle (2026-11-11)

Data: 2026-11-11. Repo: `talune-client`, com alvo no `talune-core`. Wire: sem bump.

Responde à pergunta do dono: em Coleção › Artista › Shuffle, embaralha TUDO do
artista (até fora da coleção) ou SÓ a minha coleção? Resposta curta: SÓ a minha
coleção. Na página do artista no catálogo, o shuffle embaralha TUDO do artista
(top tracks do catálogo). O botão decide a base pelo lugar onde está, e o core
decide a ordem; a UI nunca sorteia.

## 1. Decisão de escopo por origem

| Botão | Base da fila | Ordem |
| --- | --- | --- |
| Músicas › Reproduzir (coleção) | todas as favoritas (`library.query`, kind `tracks`, todas as páginas, mesmo sort da listagem) | ordem recebida, do índice 0 |
| Músicas › Aleatório (coleção) | todas as favoritas, mesma base acima | embaralhada pelo core (`play` com `shuffle: true`) |
| Álbum aberto › Reproduzir | faixas do álbum em exibição | ordem recebida, do índice pedido |
| Álbum aberto › Aleatório | faixas do álbum em exibição | embaralhadas pelo core |
| Artista no catálogo › Shuffle (página do artista fora da coleção) | top tracks do catálogo em exibição | embaralhadas pelo core (transição, §5) |
| Artista na coleção › Aleatório | SÓ as faixas salvas desse artista (favoritas filtradas por artista) | embaralhadas pelo core (WIP, §5) |
| Playlist ou mix aberto › Reproduzir | faixas da playlist em exibição | ordem recebida |
| Playlist ou mix aberto › Aleatório | faixas da playlist em exibição | embaralhadas pelo core |
| Tocar faixa avulsa (clique na linha) | lista visível a partir do índice clicado | ordem recebida |
| Busca, Explorar, Home, Feed, Mixes | itens da seção em exibição | ordem recebida ou embaralhada pelo core, conforme a ação |

Tocar a faixa avulsa mantém a lista visível de propósito: a fila reflete o que
a pessoa vê na tela. Os botões de coleção (Reproduzir e Aleatório) significam
"a coleção inteira" e por isso paginam até o total antes de montar a fila.

## 2. O que entra em cada fila

- Músicas: a fila é a coleção inteira de favoritas, sem teto. Biblioteca com
  60 favoritas e página de 50 monta fila de 60.
- Álbum aberto: só as faixas do álbum aberto, na ordem do catálogo.
- Artista no catálogo: só as top tracks exibidas na página, sem puxar o resto
  do catálogo e sem filtrar pela coleção.
- Artista na coleção: só as favoritas daquele artista, sem nada fora da
  coleção.
- Playlist ou mix: só as faixas da playlist aberta.

Nada fora da base entra na fila por inferência da UI.

## 3. Onde mora a regra

A regra mora no core (R1, R2, R6, R7 do ADR 0005 da raiz): fila, ordem,
shuffle, repeat, `previous` e `next` vivem no `talune-core`, nunca na UI.

- A UI envia intenção com a base completa: `tocarLista` com a ordem recebida
  ou `tocarEmbaralhado` com a base completa; o core decide a ordem final.
- Paginar `library.query` até o total é busca de dado, não decisão de ordem:
  a UI completa a base, o core embaralha.
- A UI não usa `Math.random` nem `Array.sort` para ordem de fila; teste de
  fonte trava isso.
- O shell traduz cada comando 1:1 para o método do wire, sem combinar
  chamadas para criar regra.

## 4. Como a UI comunica o escopo

Só com dado do core, sem inventar:

- A linha "Tocando de" vem do `QueueSource` que o core devolve: `♪ Músicas`
  para a coleção, `◉ <título>` para álbum, `♪ <título>` para artista,
  playlist e seção, `♪ Busca` para a busca. Título vazio suprime a linha.
- `item_type` e `item_id` viram link para a página; sem os dois, sem link.
- O total sob o título da coleção vem de `library.total`.
- A contagem de faixas curtidas na página de recentes vem de `itemCount` do
  catálogo, com fallback textual sem número quando ausente.

Nenhum texto de botão promete número que o contrato não devolveu.

## 5. Transição e WIP pós-1.23

Ativação do escopo saiu do WIP em 2026-11-11: o contrato é a
[`v1.24`](../../../talune-protocol/docs/specs/2026-11-11-v1-24-shuffle-por-contexto.md)
e o caminho do core está em
[`2026-11-11-shuffle-por-contexto.md`](../../../talune-core/docs/specs/2026-11-11-shuffle-por-contexto.md).
O texto abaixo fica como registro da transição.

- Reuso do campo existente `QueueShuffleParams.scope`, sem sintaxe nova. O
  cliente só envia `scope` com `hello.protocol.minor` >= 12; abaixo disso
  mantém o caminho explícito desta spec.
- Resolução no despacho: `tracks` e `favorites` pela listagem da biblioteca
  com teto de 100 antes de embaralhar (spec de escopo do core); `albums`
  sorteia um álbum e toca as faixas na ordem original; `artists` sorteia um
  artista e gira as top tracks a partir do índice `seed % tamanho`;
  `playlists` sorteia uma playlist salva e embaralha as faixas.
- Semente e pivô sobrevivem com a fila e voltam no snapshot, junto do
  `scope.kind`; `queue.unshuffle` restaura a ordem original guardada.
- Erros: kind desconhecido responde `invalid_request`; `playlists` sem
  sessão responde `unauthorized`; base vazia responde `not_found`.
- Corte do cliente só depois do wire ativo; até lá vale o caminho explícito.

Transições abertas nesta spec (atualizado em 2026-11-14):

- Detalhe do artista no catálogo: hoje o Aleatório embaralha as top tracks
  exibidas via `tocarEmbaralhado`; o alvo pós-escopo é a rotação com índice
  inicial sorteado pelo core, sem mudar a ordem do catálogo.
- Artista na coleção: hoje não há botão próprio; o alvo é um Aleatório no
  contexto da coleção cuja base é só as favoritas do artista. Exige consulta
  de favoritas por artista e o escopo ativo; até lá, o shuffle do detalhe do
  artista reflete o catálogo e não a coleção.
- Adições recentes: o tocar e o embaralhar por cartão entraram em
  2026-11-14 pelo caminho explícito (registro em §10 de
  `2026-11-11-recentes-tocavel.md`); o corte para o escopo do contrato
  continua pendente.
- Semente visível: o core devolve `seed` no snapshot da fila, mas o DTO do
  shell (`QueueView` em `src-tauri/src/engine.rs`) descarta o campo, então a
  `FolhaEmbaralhar` não tem semente a exibir. Gap de contrato: `seed` e
  `scope.kind` precisam atravessar o shell até o cliente (`QueueStatus` e
  `QueueView` em `src/lib/ipc/types.ts`).
- Escopo no shell: `play` com `scope` e `queue.shuffle` com `scope` já
  resolvem no despacho do core (`talune-engine-dispatch`), mas nenhum
  comando Tauri expõe o parâmetro; a UI não pode sortear nem inferir a base
  para compensar, então as grades de Álbuns/Artistas/Playlists seguem sem o
  `Aleatório` do cabeçalho previsto em `2026-11-11-uxui-da-biblioteca.md`
  até o shell expor `queue_play_scope` (ou `scope` em `queue_play_shuffled`
  e `queue_shuffle`).
- Filtrar favoritas por artista no cliente (paginação completa + filtro por
  `artistId`) continua vetado como substituto da consulta do core: filtrar a
  coleção inteira por página é inferência de base na UI.

## 6. Teto de 100

**Revisado em 2026-11-11:** o teto deixa de existir. `tracks` e `favorites`
no escopo devolvem a coleção inteira, com limite de segurança de 20.000
faixas. Ver `2026-11-11-shuffle-por-contexto.md` (core). O texto abaixo fica
como histórico.

O teto de 100 das specs de escopo continua valendo, com o alcance registrado
aqui em vez de mudado no código escondido: ele vale para o sorteio por escopo
no core (`queue.shuffle` com `scope`, WIP §5), que corta `tracks` e
`favorites` em 100 antes de embaralhar. A fila explícita desta spec
(`play` com `shuffle: true` e a base completa paginada) não tem teto: o
despacho preserva todas as faixas enviadas, travado por teste.

## 7. Aceite do bug da base cortada

- Biblioteca com 2+ páginas: com 3 favoritas e página de 2, o Aleatório
  entrega as 3 ao core, incluindo a que está fora da primeira tela.
- A ordem da fila de Músicas segue o sort da listagem; trocar o sort e
  apertar Aleatório muda a base na mesma ordem.
- A fila embaralhada cobre itens fora da primeira tela e, por construção do
  embaralhamento sobre a base completa, não repete faixa antes de esgotar.
- Falha na paginação mostra erro sem esvaziar a lista.
- `Math.random` e `.sort(` seguem ausentes do caminho da fila.

## 8. Fora desta fatia

- Ativação do `scope` no despacho e corte do cliente para ele.
- Botão de Aleatório do artista na coleção e consulta de favoritas por artista.
- Cursor de continuação para mix e estação.
- Filtros de escopo além da listagem (baixado, qualidade, selo).
- Sorteio ponderado por histórico.

## 9. Grupos sem Reproduzir/Aleatório

Decisão do dono, travada por teste de travamento: nestes três grupos não há
botão de fila Reproduzir nem Aleatório, e ninguém os adiciona sem reescrever
a spec. A trava não é só do rótulo: a fonte da Coleção também não pode chamar
o catálogo.

| Grupo | Onde | Por que não tem | Trava |
| --- | --- | --- | --- |
| G1 | hub `/library` (os cinco carrosséis, incluindo Adições recentes) | o carrossel é amostra de 10 por `added`, não a coleção completa; tocar continua por item, no cartão | `Library.test.ts`: hub renderizado sem "Reproduzir" nem "Aleatório", com os recentes na tela |
| G2 | grade `/library/recentes` | a lista é de álbuns salvos e faixas curtidas por `library_recent_albums`; não há base de faixas para montar fila | `LibraryRecentes.test.ts`: fonte sem `Reproduzir`, `Aleatório` nem `tocarEmbaralhado` |
| G3 | listagens `/library/:colecao` que não são Faixas (Álbuns, Artistas, Playlists, inclusive `/tudo`) | `library.query` desses kinds devolve itens, não lista de faixas; a única base completa de faixas é o kind `tracks` | `Library.test.ts`: `Músicas ganha Reproduzir e Aleatório; as demais coleções não` |

Substituições em 2026-11-11:

- **G2** é substituído por [`2026-11-11-recentes-tocavel.md`](2026-11-11-recentes-tocavel.md):
  a grade ganha tocar e embaralhar por cartão. Continua sem botão de fila no
  cabeçalho.
- **G3** é substituído por [`2026-11-11-uxui-da-biblioteca.md`](2026-11-11-uxui-da-biblioteca.md):
  Álbuns, Artistas e Playlists ganham `Aleatório` no cabeçalho, com escopo de
  contêiner, e ação por cartão. Continuam sem `Reproduzir`, porque não há base
  de faixas única para "tocar a lista".
- **G1** continua: o hub não ganha botão de fila.

Em G1 soma-se a trava de fonte: `Library.svelte` não conhece `catalogAlbum`,
`catalogPlaylist` nem `catalogArtist`; a única origem de dado da Coleção é
`library_query` com o recente próprio. Um "tocar tudo" na hub precisaria de
base que o contrato não devolve para esses kinds — pendência registrada no §8,
não convite para inventar na UI.
