# Tocando agora em tela cheia

Data: 2026-11-15. Só UI. Sem comando Tauri novo, sem campo novo no contrato e sem
rota nova. Comportamento inspirado na tela "Tocando agora" do tidalfast (MIT, só
valores de comportamento: blur, saturação, escala e crossfade) e no padrão de
diálogo do `winui-svelte` (MIT).

## 1. Mudança

- A capa da barra do player (`FaixaAtual`) deixa de ser `div` decorativa e vira
  `button` com nome acessível `player.tocando-agora.abrir` ("Abrir Tocando
  agora"). Sem faixa, o botão nasce desabilitado e o `title` diz "Nada tocando".
  O clique abre a tela cheia; a capa continua sem `alt` (imagem decorativa, o
  nome vem do rótulo do botão).
- `src/lib/tocador/tocandoAgora.svelte.ts`: store com `aberta`, `abrir()`,
  `fechar()` e `alternar()`. `abrir()` guarda o elemento com foco; `fechar()`
  devolve o foco só se ele ainda estiver na árvore (`isConnected`), no molde do
  `Dialogo`. Sem `document` no ambiente, nada quebra.
- `src/components/player/TocandoAgora.svelte`, montado no `App` fora de
  `.reprodutor`: camada `position: fixed` com `role="dialog"`, `aria-modal="true"`
  e `aria-labelledby` apontando para o `h2` da tela. Foco no botão fechar ao
  abrir (attachment), Esc fecha, `pointerdown` fora do painel fecha (o conteúdo
  nunca fecha) e o botão fechar fecha.
- Atalho `L` abre e fecha a tela quando o foco não está em campo de texto
  (`input`, `textarea`, `select`, `contenteditable`). Mora em
  `src/lib/tocador/atalhoTocandoAgora.ts` e entra no mesmo `keydown` de janela
  que já serve a barra de espaço.
- Conteúdo: só a capa grande, com teto `--tl-size-now-playing-cover`, e nada
  mais. Título, artistas e álbum saíram da tela: o metadado vive na barra do
  player, que continua visível por cima do blur. A tela não desenha transporte.
- Fundo: a mesma capa duplicada, com `filter: blur(var(--tl-size-player-blur))
  saturate(1.3)` e `scale: 1.2`, mais um véu em gradiente com
  `--tl-color-scrim` e `--tl-color-now-playing-tint`. Sem canvas e sem extrair
  cor em JavaScript.

## 2. Capa grande

`FotoFaixa` ganha `capaGrande` (`urlDaCapa(..., 640)`), calculada no `Tocador` a
partir do mesmo `TrackRef` — nenhum comando ou campo novo. O helper já devolve o
maior tamanho disponível quando não há 640, então a tela nunca pede um tamanho
que o molde não ofereça.

## 3. Movimento

Tudo dentro de `@media (prefers-reduced-motion: no-preference)`; com movimento
reduzido a tela é estática. Entrada do painel com `--tl-motion-base`, revelação
da capa com `--tl-motion-cover` e deriva lenta do fundo com
`--tl-motion-backdrop`. A troca de faixa remonta a capa (`{#key}`), então a
revelação funciona como crossfade de entrada; a camada antiga sai na hora.

## 4. Tokens e lacunas

| Referência (tidalfast) | Token usado | Lacuna |
| --- | --- | --- |
| blur 28 px | `--tl-size-player-blur` (24 px) | falta token de blur de tela cheia |
| saturate 1.3 | literal unitário no `filter` | valor de comportamento, sem cor nem tamanho |
| escala 1.18 → 1.26 | `scale: 1.2` → `1.26` | sem token de escala |
| crossfade 0.65 s | `--tl-motion-cover` (300 ms) | token de crossfade longo não existe |
| scrim radial + véu | `--tl-color-scrim` + `--tl-color-now-playing-tint` | sem token de gradiente |

Nenhum token novo foi criado: token nasce no `talune-design`.

## 5. Camadas

A tela é apresentação: lê o estado do `Tocador` e envia intenções 1:1 pelos
métodos que a barra já usa. Não mapeia método do wire, não infere campo e não
guarda verdade. Sem `id` de artista ou de álbum, o texto fica simples.

## 6. Verificação

- `tocandoAgora.test.ts`: estado, alternância, devolução de foco, alvo fora da
  árvore e ambiente sem `document`.
- `atalhoTocandoAgora.test.ts`: L nas duas caixas, modificadores, repetição,
  evento já tratado e campo de texto.
- `TocandoAgora.test.ts`: capa grande, título, artista e álbum; links com e sem
  id; vazio sem imagem; diálogo modal rotulado; fechar por botão, Esc e fundo;
  reuso de `Controles`/`Progresso`; fundo com blur de token; CSS sem literal de
  cor, tamanho ou duração; animação só com movimento permitido.
- `FaixaAtual.test.ts`: capa como botão com rótulo, desabilitada sem faixa e
  sem `aria-hidden`.
- `Tocador.test.ts`: `capaGrande` pede o maior tamanho disponível.
- `App.test.ts`: atalho L antes do espaço, tela montada fora do reprodutor e
  fechada na partida.

## 7. Validação manual pendente

- Abrir pelo clique na capa e por L; fechar por Esc, pelo botão e pelo fundo;
  conferir a devolução do foco à capa da barra.
- Trocar de faixa com a tela aberta e ver a capa e o fundo acompanharem.
- Ligar "reduzir movimento" no sistema e confirmar a tela estática.
- Ver a capa grande em faixa com molde pequeno (só 160/320) e sem capa.

## 8. Revisão de 2026-11-16: sem fila própria

A tela tinha uma aba Fila com uma lista embutida, o que criava uma segunda fila
ao lado do `aside` da barra, com outra composição. A lista embutida saiu: a fila
é uma só e o `aside` sobe para a camada do diálogo, ficando visível por cima
desta tela (ver [2026-11-09-painel-fila.md](2026-11-09-painel-fila.md),
seções 12 e 13).

O cabeçalho volta a ter abas na posição do TIDAL, no alto à direita: a pílula
`Letras` (`player.tocando-agora.letras`, desabilitada, com
`player.tocando-agora.letras-em-breve` no `title`) e um botão de fila
(`player.tocando-agora.abrir-fila` / `fila.fechar`, com `aria-pressed`) que
alterna o `aside` sem fechar a tela. Com a fila aberta o painel ganha
`padding-inline-end` (`data-fila`), e a capa recentraliza à esquerda dele.

Com o painel aberto, o Tab do diálogo inclui os focáveis de
`[data-fila-painel]`, e o Esc só fecha a tela quando o foco está dentro dela.

## 9. Revisão de 2026-11-16: só a capa, fila como texto e arrasto

- O metadado saiu da tela. Ficou só a capa, centrada, com lado
  `min(--tl-size-now-playing-cover, 63% de --altura-miolo, 100%)`. O `.painel`
  declara `grid-template-columns: minmax(0, 1fr)` para o `100%` ter base
  definida — sem isso a coluna implícita vira `auto` e a capa colapsa.
- Sem texto "Tocando agora" na tela: o diálogo usa `aria-label` e a faixa do topo
  fica só com as abas.
- As abas são texto: `Fila de reprodução` (`fila.painel-rotulo`) com
  `aria-pressed`, `Letras` desabilitada e o fechar com o glifo `minimizar`
  (`bx-minimize` do boxicons).
- A faixa das abas é `position: absolute` na `.camada`, 32 px abaixo do topo —
  logo abaixo dos botões de janela, não em cima deles: em `inset-block-start: 0`
  quem recebia o clique era a faixa de arrasto da barra de título, que vive na
  camada 400 e cobre a tela cheia (200). Como ela fica abaixo dos botões e não
  divide a linha com eles, a borda direita é a mesma nas duas plataformas:
  `inset-inline: 0` com `padding-inline: var(--tl-space-md)`. Com a fila aberta,
  acima de 64rem, recua para a esquerda do painel para não ficar atrás dele.
- Sem faixa tocando a tela não abre: `L` não alterna e, se a fila esvaziar com a
  tela aberta, o `App` fecha sozinho (`temFaixa`).
- Arrastar a janela voltou a funcionar com a tela aberta. Causa: quando
  `BarraTitulo` entra em `data-sobre`, `.marca` sai do layout e a auto-colocação
  do grid jogava `.arrasto` na coluna 1 (`auto`), com largura 0 — sem ponto de
  hit-test, sem arrasto. Agora `.marca`, `.arrasto` e `.controles` declaram
  `grid-column: 1`, `2` e `3`; medido no Edge headless, `elementFromPoint` no
  topo devolve `.arrasto` com `data-tauri-drag-region`.

- `.aba`, `.fechar`, `.miolo`, `.capa` e `.erro` tinham ficado dentro de um
  `@media (width >= 64rem)` aberto por engano e nunca fechado. Abaixo de
  1024 px, o fechar colapsava a 0×0 (sem `inline-size`/`block-size`) e o
  `.capa-imagem` ficava sem regra, saindo no tamanho intrínseco — a capa
  gigante. O bloco voltou à raiz do `<style>`; medido no Edge headless em 760,
  980, 1280 e 1530 px, o fechar fica 32×32 com `elementFromPoint` nele e a capa
  em 142, 230, 243 e 321 px. `TocandoAgora.test.ts` confere o equilíbrio das
  chaves e a profundidade zero dessas regras.

O `TocandoAgora.test.ts` cobre a ausência de metadado e de link, a pílula
`Fila de reprodução`, o glifo `minimizar` e a capa centrada;
`barraTitulo.test.ts` e `botoesJanela.test.ts` travam a coluna de cada parte da
barra de título.

## 10. Revisão de 2026-11-16: foco, Esc e fundo

- O Tab da tela cheia nunca chegava aos controles da barra: `focaveis()` montava
  as raízes só com a `.camada` e, com a fila aberta, `[data-fila-painel]`. A
  `.reprodutor` é visível por cima da tela (diálogo na 300) e fica fora dela,
  então play/pausa, seek e volume ficavam inalcançáveis. Ela agora entra nas
  raízes do ciclo de foco junto com o diálogo.
- O Esc tinha o mesmo furo: só fechava quando o foco estava dentro de
  `.camada`, e um clique em qualquer botão da barra desligava o atalho. Agora
  fecha também com o foco em `.reprodutor` ou em `[data-fila-painel]`, sempre
  respeitando o bail-out por `evento.defaultPrevented`, que é o que deixa o Esc
  do `Volume` e da `FolhaQualidade` vencer antes.
- O fundo podia ficar de outro álbum: o `onload` de uma capa anterior podia
  chegar depois da capa corrente e escrever por último. Cada execução do
  `$effect` ganha um número de versão no closure e só o `onload` da versão
corrente escreve `fundoSrc`; sem capa, o fundo é limpo. Sem
`setTimeout` solto.

`TocandoAgora.test.ts` e `atalhoEspaco.test.ts` cobrem as regras novas; o
z-index do arrasto do macOS (`--tl-z-toast`) está em `App.test.ts`.

## 11. Atalho de espaço

A barra de espaço alterna reprodução quando o foco não está num controle que
consome espaço. Ordem do guard em `src/lib/tocador/atalhoEspaco.ts`:

1. tecla diferente de espaço: não age;
2. `ctrlKey`/`metaKey`/`altKey`/`shiftKey`, `repeat` ou `defaultPrevented`:
   não age;
3. campo de texto (`input`, `textarea`, `select`, `[contenteditable]`):
   não age;
4. controle onde espaço tem função própria (`checkbox`, `radio`, `switch`,
   `slider`, `combobox`, `listbox`, `option`, `tab`, `menuitem`,
   `menuitemcheckbox`, `menuitemradio`, `treeitem`, `gridcell`, `spinbutton`,
   `textbox`, `searchbox`): não age;
5. controle local do player (`closest('.reprodutor')`, o que cobre a barra e a
   folha de qualidade): não age, para o botão focado responder;
6. fora disso, age — inclusive com cartão, link ou `body` em foco.

Regra de 2026-11-16: `button`, `a[href]` e `summary` saíram da lista de
bloqueio; antes, clicar num cartão deixava o foco nele e o espaço parava de
alternar. `atalhoEspaco.test.ts` trava a ordem completa.

O `role="dialog"` não entra na zona local: com ele, a tela cheia ficaria imune
— o foco nasce no botão fechar e o espaço não faria nada ali. Menus continuam
protegidos pelo próprio papel (`menuitem`, `menuitemradio`).
