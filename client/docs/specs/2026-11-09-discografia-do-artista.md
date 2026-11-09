# Discografia do artista em página própria

Data: 2026-11-09. Branch: `feat/artista-discografia`. Wire: `1.18`
(`catalog.artist` com `top_tracks`, `albums`, `singles` e `compilations`, cada
seção com `total` e `next_cursor`; `catalog.more { cursor, limit }`). Código:
`src/routes/ArtistSection.svelte`, `src/lib/discografia.ts`,
`src/lib/router/routes.ts`, `src/routes/Detail.svelte`,
`src/lib/ipc/commands.ts`, `src/lib/ipc/types.ts`,
`src-tauri/src/commands/mod.rs`, `src-tauri/src/engine.rs` e
`src-tauri/commands.rs`.

## 1. Objetivo

O "Ver tudo" de cada seção da página do artista deixa de expandir a lista no
lugar. Ele navega para `#/artist/<id>/<secao>`, uma página dedicada com título
`<seção> de <artista>`, contador do total vindo do core, grade (ou lista em
`top_tracks`) e paginação incremental.

Seções atendidas: `top_tracks`, `albums`, `singles` e `compilations`.

## 2. Decisões

1. A página dedicada é uma rota nova na tabela do `svelte-spa-router`:
   `/artist/:id/:secao`. O `id` é o mesmo do artista; a `secao` é o `id` da
   seção que o core devolve, sem tradução no caminho.
2. A página carrega uma vez `catalogArtist(id)` e escolhe a seção pelo `id`.
   Cada página seguinte vem de `catalog.more { cursor }`, que devolve uma
   `CatalogPage` com a mesma seção e o novo `next_cursor`. Sem cursor, é fim;
   o botão "Carregar mais" desaparece.
3. `total`, `next_cursor` e os itens vêm do core. A UI não conta no cliente,
   não recalcula página e não simula fim de lista.
4. O contador usa `total` da seção. `total` ausente esconde o contador; não se
   usa o tamanho da lista carregada como substituto.
5. "Carregar mais" é um botão acessível e também dispara ao chegar perto do fim,
   por `IntersectionObserver` no sentinela do rodapé. As duas entradas usam a
   mesma função, com guarda de concorrência.
6. Estados da página: esqueleto no primeiro carregamento, erro com "Tentar de
   novo", vazio quando a seção não existe ou não tem item. Erro de página
   seguinte aparece inline e mantém os itens já carregados.
7. A regra de "Lançamento recente" mora no core: a página usa a seção
   `latest_release` de `catalog.artist` quando ela existe. A UI não aplica
   janela de data própria; seção ausente significa que o core não considerou
   nenhum álbum recente.
8. Controle de seguir artista não é criado: o contrato atual não tem método de
   favoritar ou seguir artista, só o filtro `favorites` de biblioteca. Pela R8,
   o controle não aparece e não é simulado.
9. Na página do artista, "Lançamento recente" e "Músicas populares" ficam na
   mesma faixa horizontal: lançamento em coluna estreita à esquerda, populares
   em coluna larga à direita, em grade de duas colunas com capa pequena, título,
   metadado e menu de ações. Sem `latest_release`, populares ocupam a largura
   toda. Em largura estreita, por container query, o lançamento empilha acima
   das populares.

## 3. Testes

- Tabela de rotas inclui `/artist/:id/:secao` e mantém as anteriores.
- `lancamentoDoCore` devolve o item da seção `latest_release` e nada quando a
  seção não existe; não há janela de 90 dias no cliente.
- Página do artista usa a faixa de duas colunas, com populares em largura total
  sem lançamento e empilhamento por container query.
- `mesclarItens` mantém a ordem do core e descarta id repetido.
- `tituloDaSecao` e `rotuloDoTotal` montam o texto a partir do `id` e do total.
- Página de discografia contém "Carregar mais", `IntersectionObserver`,
  esqueleto, erro com retry e vazio.
- O DTO `CatalogDetailSection` expõe `total` sem segredo.
- `catalog_more` está na lista fechada de comandos e na capability.
