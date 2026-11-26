# Explorar como hub de descoberta

Data: 2026-11-10. Repo: `talune-client`. Wire: `1.21`; `catalog.explore`
entrou na `1.19`. Skills: `spec-driven-development`, `api-and-interface-design`.

## 1. Problema

Explorar era uma rota vazia: título, promessa de gêneros futuros e três
atalhos para Busca, Coleção e Home. A decisão do dono é que Explorar seja o hub
da pesquisa, para descobrir o que o usuário ainda não conhece: masters/HiRes,
lançamentos de artistas que ele ouve ou pode ouvir, novidades, principais e
vídeos. Explorar não repete o Feed e não parece a Home.

## 2. Fronteira entre Home, Feed e Explorar

| Tela | Rota | Fonte | Papel |
| --- | --- | --- | --- |
| Home | `/` | `catalog.home { feed? }` | o que a sessão já traz, feed por feed (`for_you`, `editorial`, `uploads`), com herói de continuar |
| Feed | `/feed` | ainda sem método | só o que quem o usuário segue publicou |
| Explorar | `/explore` | `catalog.explore` | catálogo inteiro: novidades, principais, vídeos e o que o core publicar como descoberta |

Regras de fronteira:

- Explorar não tem abas de feed, herói de continuar nem convite de Uploads;
  esses três sinais pertencem à Home e ao Feed.
- Explorar não conhece seguidores. Se um dia o Feed existir, o recorte de
  seguidos continua no Feed; Explorar segue no catálogo.
- A UI desenha as seções na ordem do core, com o título e o subtítulo que o
  core manda. Não renomeia, não reordena e não inventa seção.

## 3. Decisão de contrato

`catalog.explore` já existia no `talune-protocol` (`1.19`) e no
`talune-core`, com a normalização v1 da home, leitura de `pages/explore` e de
até dois links `pages/explore_*` do módulo `PAGE_LINKS` (New/Top). Faltava
expor o método no shell e desenhar a tela.

Nesta etapa entra **só** isso: shell e UI sobre `catalog.explore`. Não há bump
de wire nem de artefato. A justificativa é a regra do ADR 0003: um incremento
MINOR só se justifica quando destrava a etapa; aqui não destrava.

Pendências de contrato, com o dono de cada uma:

1. **Gêneros, humores e décadas (pílulas).** O TIDAL publica essas listas em
   `PAGE_LINKS_CLOUD` e em páginas `pages/genre_*`, `pages/mood_*` e
   `pages/decade_*`. O contrato não tem tipo de item para link de página, e o
   core descarta o módulo porque o item não é álbum, artista, playlist, faixa
   nem vídeo. Um tipo de item sozinho não destrava a navegação: falta também um
   método de leitura de página com allowlist de caminho (`pages/`, fora de
   `pages/data/`, sem `..`), capability própria e fixtures. Isso é um incremento
   próprio em `talune-protocol` + `talune-core`, não um ajuste desta tela.
2. **HiRes/Masters.** Não há seção de HiRes em `pages/explore` nem parâmetro de
   tier em `CatalogExploreParams`. A UI não infere tier a partir de
   `quality_tier` de item: o selo do item existe, a seção não. Precisa de seção
   publicada pelo core (página de HiRes ou filtro de tier no método).
3. **"Ver tudo" por seção.** `CatalogSection.next_cursor` só serve para
   `catalog.more`, que devolve página de detalhe; não há página de seção nem
   página de link. Até existir, a tela não desenha "Ver tudo": melhor ausência
   do que link morto.
4. **Vídeos completos.** O core segue `pages/explore` e os links
   `pages/explore_*`; `pages/videos` não é seguido, e a seção de vídeos só
   aparece quando a página principal ou Novidades trazem `VIDEO_LIST`. O
   playback de vídeo continua WIP por decisão anterior (sem ticket opaco e sem
   caminho de mídia no cliente).

## 4. Shell

- Comando `catalog_explore { limit?, country?, locale? }`, 1:1 com
  `catalog.explore`, no padrão dos comandos de catálogo: validação de limite
  `1..=100`, `country`/`locale` só quando não vazios, sem combinar chamadas.
- DTO reaproveita `CatalogHomePage`/`CatalogHomeSection`/`CatalogHomeItem`,
  porque a resposta é a mesma `CatalogPage` normalizada. Nenhum campo novo e
  nenhum campo de segredo, token, URL assinada ou e-mail.
- Fake atrás de `TALUNE_FAKE=1`, com três seções plausíveis na forma do
  contrato: `new_releases` (álbuns), `top_hits` (faixas, layout `list`) e
  `videos` (item `video` sem `image_id`).
- Permissão `allow-catalog-explore` na capability da janela e entrada na lista
  fechada de `commands.rs`.
- Sem evento: `catalog.explore` é leitura e não muda estado de sessão, fila ou
  biblioteca.

## 5. UI

`src/routes/Explore.svelte` passa a ser a hub:

- sem cabeçalho editorial: a página vai direto ao conteúdo e o `h1` fica só
  para leitor de tela (`tl-visualmente-oculto`), mantendo o foco da rota em
  `data-focus-key="route-explore"`;
- sem fileira de pílulas: a página desenha direto os trilhos, sem
  navegação/âncora; sem gênero, humor ou década até o contrato permitir;
- um `Trilho` por seção, na ordem do core, com `h2` e subtítulo visíveis
  vindos do core (`titulo={secao.title}`, `subtitulo={secao.subtitle}`) e as
  setas do trilho; o subtítulo só aparece quando o core o manda. Os cartões
  vêm em seguida, com `Cartao` para álbum, artista, playlist e faixa e estado
  de carregando/erro/vazio com `Esqueleto`, `Falha` e `Vazio`;
- vídeo com moldura 16:9, glifo de vídeo e selo "Vídeo", sem capa inventada e
  sem ação de abrir ou tocar: `catalog.video` não está no shell nesta etapa e a
  reprodução de vídeo não está no contrato do cliente;
- seção travada para visitante vira convite para entrar, nunca conteúdo;
- rodapé com link para a Busca existente, sem prometer filtro por seção.

Tocar faixa envia `source { kind: "section", title: "Explorar" }`. Tocar álbum,
artista ou playlist usa a mesma intenção das outras telas (`tocarLista` com a
origem da coleção); vídeo não toca.

## 6. Testes

- `src-tauri`: `catalog_explore_params` (campos e limite), mapeamento da
  fixture `catalog.explore.json`, fake com as três seções, vídeo sem
  `image_id` e DTO sem nome proibido.
- `src/lib/ipc/boundary.test.ts`: wrapper 1:1 do comando e DTO devolvido sem
  remontagem.
- `src/lib/ipc/navegador/respostas.test.ts`: página do mock do navegador com
  `new_releases`, `top_hits` e `videos`.
- `src/routes/explore.test.ts`: título da página só para leitor de tela e foco
  da rota, ausência de cabeçalho editorial, ordem das seções, filtro de seção
  vazia/travada, convite, ausência da fileira de pílulas (sem `nav`, sem
  âncora), `h2` e subtítulo por seção com os textos do core, setas por trilho,
  vídeo 16:9 sem link, esqueleto, erro, vazio, ausência de "Ver tudo", helper
  de item e tripwires de HTML cru e de rede.
- `src/components/comum/VerTudo.test.ts` e `Trilho.test.ts`: ver tudo como link
  com nome acessível, sem padding/borda, sublinhado só no hover; passo de um
  cartão (largura do cartão mais a folga) e deslocamento travado nas bordas.
- `src/components/comum/GradePaginada.test.ts`: ver tudo com destino vira link
  e, sem destino, continua expandindo a grade.
- `src/lib/tocador/origem.test.ts`: vídeo e faixa não viram origem de coleção.

Sem rede real: o shell usa fake e a UI usa `mockIPC` no navegador.

## 7. Riscos e limites

- A página real do TIDAL não foi exercitada nesta entrega; os testes usam
  fixture do contrato e fake.
- A seção de vídeos depende de `VIDEO_LIST` na página principal ou em
  Novidades. Se a página real não trouxer vídeo, Explorar simplesmente não
  desenha a seção, sem erro e sem placeholder inventado.
- Explorar herda o limite de 24 seções e o teto de itens da normalização do
  core; a UI não pagina seções e não pede `catalog.more`.
- Nada foi validado no app Tauri em execução; a conferência foi por
  `svelte-check`, `vitest` e `cargo test`.

## 8. Fora desta etapa

- Gêneros, humores e décadas, com página própria e "Ver tudo".
- Seção de HiRes/Masters.
- Detalhe e reprodução de vídeo.
- Paginação de seção e "Ver tudo".
- Feed de quem o usuário segue.

## 9. Revisão de 2026-11-10

Decisões do dono sobre a tela e sobre os trilhos em geral:

- saem o cabeçalho editorial (sobretítulo, título visível e texto
  introdutório); ficam uma única fileira de pílulas como navegação/âncora e
  os trilhos logo abaixo (a retirada dos `h2`/subtítulos de seção desta revisão
  foi revertida na revisão seguinte, seção 10);
- "ver tudo" vira link (`VerTudo`), menor que as setas do trilho, sem padding
  nem borda, com sublinhado só no hover e nome acessível por seção; Home manda
  `#/search` quando o core devolve `next_cursor` e o Detalhe manda a rota da
  seção da discografia;
- as setas do trilho passam a andar exatamente um cartão por clique: o passo é
  a largura de um cartão mais a folga entre eles, medido no DOM com
  `getBoundingClientRect` e `columnGap`, recalculado pelo `ResizeObserver` e
  pelo resize da janela; o deslocamento trava nas bordas, nos dois sentidos, e
  a rolagem suave continua só sem `prefers-reduced-motion: reduce`;
- setas e "ver tudo" mantêm rótulo acessível e foco visível por token.

## 10. Revisão de 2026-11-10 (headings das seções)

O dono classificou como bug a retirada de todos os headings visíveis do
Explorar. A regra vigente passa a ser:

- a **página** não tem título nem subtítulo visíveis: o `h1` "Explorar" fica só
  para leitor de tela, com `data-focus-key="route-explore"`;
- cada **seção** volta a ter `h2` e subtítulo visíveis, com o `title` e o
  `subtitle` que o core manda, sem renomear nem inventar texto; o `Trilho` desenha
  os dois (a propriedade `tituloVisivel` continua existindo para quem não quer
  heading, como os carrosséis da hub da Coleção);
ficam como estavam as setas por trilho e a ausência de "Ver tudo"
  (pendência de contrato, seção 3, item 3); o trilho só desenha o link quando
  recebe um destino real. A fileira de pílulas sai na seção 11.

 ## 11. Revisão de 2026-11-11: sem pílulas

 A fileira de pílulas-âncora ("nesta página") sai da página. Ficam os trilhos
 com `h2` e subtítulo do core, setas por trilho e "ver tudo" quando o contrato
 permitir (hoje o Explorar segue sem "ver tudo", seção 3, item 3). Sem âncora,
 sem `id` de seção e sem `scrollIntoView`: a página desenha direto as seções na
 ordem do core. Testes em `explore.test.ts` travam a ausência do `nav` e das
 pílulas e a permanência dos trilhos.

O mesmo corte vale para as demais páginas do shell: título e subtítulo da
página nunca aparecem, `h1` só para leitor de tela com `data-focus-key`; os
headings de seção dentro da página são conteúdo e permanecem.
