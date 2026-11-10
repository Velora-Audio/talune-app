# Página de mixes

Data: 2026-11-09. Repo: `talune-client`. Wire: `talune-protocol` 1.21
(crate 0.19.0).

Base: `../../talune-protocol/docs/specs/2026-11-09-v1-21.md` e
`../../talune-core/docs/specs/2026-11-09-colecao-mixes.md`.

## 1. Contexto

A coleção tinha a área "Mixes e rádios" como "Em construção": a UI não tinha
método para pedir os mixes sem filtrar a home, o que violaria a regra dura de
camada. A wire 1.21 acrescenta `collection.mixes`, que devolve os mixes
pessoais e favoritos numa chamada, em `CatalogPage` com seções `mix_list`.

A página do TIDAL traz só mixes, sem rádios: nenhuma seção de rádio é
inventada. O título da página é "Mixes"; a decisão final do nome fica com o
dono.

## 2. Decisão

### Shell

- Comando `collection_mixes`, 1:1 com `collection.mixes`. Parâmetros
  `limit?` (1 a 100) e `cursor?` (opaco, de `CatalogSection.next_cursor`); só
  entram no `params` quando presentes. O `hello` não muda: a negociação confere
  só o `major`, e o `minor` 21 chega no `ProtocolVersion::CURRENT` do pin
  0.19.0.
- Resultado `CatalogDetailPage`, o mesmo DTO de `catalog.more`: seções na ordem
  do core, sem filtrar `kind` na UI. Modo fake devolve a forma da fixture
  (`mod-my-mixes`, item `playlist` com capa em ticket `t:`, `next_cursor`
  `cur-mixes-2` na primeira página).
- Permissão `allow-collection-mixes` na capability, na mesma posição de
  `COMMANDS`.

### UI

- Rota `/library/mixes`, registrada antes de `/library/:colecao`, com
  `src/routes/Mixes.svelte`. Título "Mixes" e link "Ver todas as coleções".
- Uma grade de `Cartao` tipo `playlist` por seção devolvida, na ordem do core,
  com capa por `urlDaCapa` (o ticket `t:` passa pelo esquema `talune-cover`).
  Paginação por cursor opaco com "Carregar mais" por seção; a continuação
  mescla sem duplicar ids.
- Estados `Esqueleto` (grade), `Falha` (erro com retry, offline só no
  `engine_unavailable` do contrato) e `Vazio` (página sem mixes não é erro).
- Clique abre o detalhe existente (`#/detail/<id>?tipo=playlist`); tocar busca
  as faixas por `catalogPlaylist` e usa a fila existente (`tocarLista` com
  origem `playlist`), caindo no detalhe em caso de falha.
- `/library` continua linkando `/library/mixes` pela hub; a entrada `mixes` sai
  do mapa WIP de `Library.svelte` (o padrão de `recentes`, que tem rota
  própria). A barra lateral segue com as quatro áreas, sem WIP de mixes.

### Mock do navegador

- `MIXES` em `src/lib/ipc/navegador/dados.ts` e `collection_mixes` em
  `respostas.ts`, no formato do contrato, paginando em `cur-mixes-2`.

## 3. Testes

- `engine.rs`: params só com o presente, recusa de limite/cursor fora do
  contrato, mapeamento de seção `mix_list` em ordem e recusa de resultado fora
  do contrato, fake paginando como a fixture.
- `mixes.test.ts`: wrapper 1:1 e defaults nulos.
- `respostas.test.ts`: mixes no formato do contrato com cursor.
- `Mixes.test.ts`: rota do detalhe, mapeamento sem filtro, mescla sem duplicar,
  erro do shell, fonte com `collectionMixes`, grade playlist, tocar pela fila e
  sem HTML cru.
- `routes.test.ts`: `/library/mixes` antes de `/library/:colecao`.

## 4. Fora de escopo

- Rádios salvos ou lista de rádios: sem entidade no TIDAL.
- Salvar/remover mix: `library.save`/`library.remove` já cobrem.
- Detalhe do mix: `catalog.playlist` já resolve.
