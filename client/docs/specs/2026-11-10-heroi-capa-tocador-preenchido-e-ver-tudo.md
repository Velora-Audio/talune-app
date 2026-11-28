# Capa do herói, glifos preenchidos do tocador e "Ver tudo" da Home

Data: 2026-11-10. Repo: `talune-client`. Sem mudança de contrato nem de comando.

## 1. Decisões do dono

1. O herói da Home sempre mostra a capa, seja de álbum, artista, playlist ou
   faixa.
2. Todo botão de transporte e de ação do tocador usa glifo preenchido (`bxf`).
3. "Ver tudo" da Home abre a listagem real por `catalog_more`; a seção de
   Custom Mixes leva direto a `/library/mixes`.
4. Páginas não mostram título nem texto de descrição visíveis. O `h1` fica só
   para leitor de tela, com `data-focus-key`.

## 2. Herói: capa sempre presente

Causa: o herói só desenhava a capa quando `urlDaCapa(images, imagemId, 640)`
devolvia URL. Sem molde `images`, sem `imagemId` ou com id rejeitado, o bloco
inteiro sumia e o texto ocupava a linha toda. O mesmo valia quando a imagem
falhava ao carregar: `img[data-capa-falhou]` fica `visibility: hidden`, e como
o `<img>` era o único conteúdo, o espaço da capa desaparecia. Os dois casos
atingem qualquer tipo, mas o herói vindo de `library.recents` (artista,
playlist ou faixa, cuja `image_id` é a capa da faixa do snapshot) e o item do
feed sem `imageId` (vídeo, faixa) são os que mais caem aí. Não foi possível
reproduzir contra um core real nesta entrega.

Regra nova:

- `HeroContinuar` recebe `tipo` (`album`, `artist`, `playlist`, `track`,
  `video`) e sempre renderiza o bloco `.capa`, com fundo `--tl-color-surface-raised`.
- O glifo do tipo (`album`, `artista`, `lista-musica`, `musica`, `video`) fica
  atrás da imagem; sem imagem, ou com imagem que falhou, o glifo é a capa. Sem
  `tipo`, o glifo é `musica`.
- Artista mantém o recorte redondo, como no `Cartao`.
- A imagem continua vindo só de `imagemId` e `images`; a UI não busca outra
  capa nem deduz id (R2).
- A Home passa `tipo` nos dois caminhos: `ultimoOuvido.tipo` e `destaque.type`.

Referência visual: `labs/UI-MOCKS/variante-merged/componentes/hero-continuar.html`
(capa grande à esquerda; chamada, título, subtítulo, meta, progresso e ações à
direita). Nenhum código do mock foi copiado.

## 3. Tocador: glifos preenchidos

- `BotaoIcone` passa `preenchido` ao `Icone`, o que cobre `Controles`,
  `PlayerPill` e `PlayerBar`: embaralhar, anterior, tocar, pausar, próxima,
  repetir, fila, favorito, reticências, letra e dispositivo.
- `Volume` também usa `preenchido` (mudo, baixo, alto, travado e o botão de
  mudo do painel).
- Repetir uma faixa (`repetir-1`) já é vetor próprio preenchido.
- Ficou em outline: nada. Todo glifo usado nesses botões tem
  `.bxf.bx-<glifo>` em `@boxicons/core/fonts/filled/boxicons-filled.min.css`
  (`bx-shuffle`, `bx-skip-previous`, `bx-play`, `bx-pause`, `bx-skip-next`,
  `bx-repeat`, `bx-queue`, `bx-heart`, `bx-dots-horizontal`, `bx-captions`,
  `bx-speaker`, `bx-volume-mute`, `bx-volume-low`, `bx-volume-full`,
  `bx-lock`). O teste de `BotaoIcone` lê esse CSS e falha se um glifo do
  tocador perder a variante; se isso acontecer, o glifo sai da lista com o
  motivo registrado aqui.
- Fora do escopo: ícones de navegação (rail, barra de navegação), cartões e
  listas, que seguem como estavam.

## 4. "Ver tudo" da Home

- `destinoDaSecaoHome` (`src/lib/verTudo.ts`): sem `next_cursor`, sem link;
  seção `kind: "mix_list"` com `next_cursor` vai direto a `#/library/mixes`,
  sem listagem intermediária; as demais vão a `#/view-all?cursor=…&titulo=…`.
  `#/search` deixa de ser destino.
- Rota `/view-all` (`src/routes/ViewAll.svelte`): continua a seção com
  `catalog_more(cursor)`, em grade de `Cartao`, com "Carregar mais",
  `IntersectionObserver`, esqueleto, falha com retry e vazio. O cursor é
  opaco e viaja só na querystring.
- `catalog_more` continua depois dos itens que a Home já mostrou. Por isso a
  listagem parte dos itens da seção em `estadoHome` (achada pelo cursor) e
  acrescenta as páginas seguintes sem duplicar por `id`. Em recarga direta da
  URL, sem a Home em memória, a lista começa na continuação.
- Os cartões da listagem abrem o item (faixa abre o álbum com `?faixa=`) e o
  artista. Não há botão de tocar: a lógica de reprodução da Home é local ao
  componente e não foi duplicada. Fica como pendência se o dono quiser.
- Seção de mixes sem `next_cursor` não ganha link (regra existente: ver tudo
  só com `next_cursor`).

## 5. Sem títulos visíveis

- `ViewAll`: só o `h1` invisível (`tl-visualmente-oculto`,
  `data-focus-key="route-view-all"`), com o título da seção ou "Ver tudo".
- `Mixes`: saem "Mixes" e "Mixes pessoais e favoritos, na ordem devolvida pelo
  core."; o `h1` fica invisível com `data-focus-key="route-library-mixes"`. O
  link "Ver todas as coleções" e os `h2` de seção devolvidos pelo core ficam.
- Home: o `h1` já era invisível. Os títulos de cada trilho são rótulo de
  conteúdo vindo do core e ficam.

## 6. Testes

- `src/lib/verTudo.test.ts`: rota, leitura da querystring, destino por seção,
  mixes direto, mapeamento e mesclagem da listagem, destino do item.
- `src/routes/ViewAll.test.ts`, `src/lib/router/routes.test.ts`,
  `src/routes/Home.test.ts` (trocou a asserção de `#/search`),
  `src/routes/Mixes.test.ts`.
- `HeroContinuar.test.ts`: espaço da capa por tipo sem imagem, sem molde e sem
  id; imagem por tipo; glifo padrão.
- `BotaoIcone.test.ts` e `Volume.test.ts`: `bxf` em todos os glifos e prova de
  que a fonte preenchida os tem.
