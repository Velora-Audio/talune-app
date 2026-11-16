# Painel lateral da fila

Data: 2026-11-09. Branch: `fix/fila-aside`. Repositório: `talune-client`.

Status: implementado no cliente. Revisada em 2026-11-09 para a wire 1.20:
histórico por execução com cursor e evento, reordenar, menu de ações e sem borda.

## 1. Problema e impacto

O botão Fila da barra do player estava desabilitado e a rota `/queue` era um
placeholder. O usuário não via a ordem da fila, a faixa atual nem a origem, e
não conseguia pular para uma faixa específica, reordenar as próximas nem limpar
a fila sem parar a reprodução.

## 2. Evidência de contrato

`talune-protocol`:

- `queue.get` devolve `QueueSnapshot` com `tracks` (ids), `index`, `seed`,
  `shuffled` e `source`;
- `queue.changed` devolve `QueueChanged { length, index }`;
- `queue.set` recebe `QueueSetParams { tracks, index, source? }` e substitui a
  fila inteira;
- `play` recebe `PlayParams { tracks, index, ... }`;
- `QueueSource { kind, title, item_type?, item_id? }`;
- não existe método de salvar a fila como playlist;
- não existe método de mover ou remover uma faixa dentro da fila;
- `library.history { limit?, cursor? }` devolve uma linha por execução, mais nova
  primeiro, com `play_id`, `track_id`, metadados opcionais, `played_at` e
  `next_cursor`;
- `library.historyChanged {}` avisa que uma execução elegível foi gravada; o shell
  a traduz para `talune://library-history-changed`.

`talune-engine-dispatch` e `talune-player` (leitura, sem edição):

- `queue.set` com `tracks` vazio limpa a fila e para a reprodução;
- `queue.set` com lista não vazia chama `queue.reset` (descarta a ordem
  original guardada para o unshuffle) e `Player::set_queue`;
- `Player::set_queue` não reinicia a faixa quando a faixa em `tracks[index]` é
  a que já está tocando: só troca a lista, o índice e a origem. Se a faixa de
  `index` for outra, ele inicia essa faixa.

## 3. Decisão

- O painel é um `aside` ancorado à direita do shell: ocupa a terceira coluna
  do grid da casca (`auto minmax(0, 1fr) auto`) só enquanto está aberto, e a
  rota fica ao lado dele. A largura vem do token `size.queuePanel`
  (`--tl-size-queue-panel`). O painel é um cartão solto na coluna: borda
  hairline, raio `--tl-radius-lg`, fundo misturado com o da janela e sombra
  `--tl-elevation-3`, com um passo de `--tl-space-sm` até a borda direita da
  janela. A estratégia de entrada sem solavanco está na seção 11, que substitui
  as seções 9 e 10 no que divergirem.
- A altura termina onde a linha do grid termina. A barra do player compacta tem
  linha própria abaixo (ver
  [2026-11-09-player-pill.md](2026-11-09-player-pill.md), seção 11); na variante
  flutuante, que sobrepõe a linha do conteúdo, a coluna recua pela variável
  `--fila-recuo-inferior` da casca (`--reprodutor-altura` mais
  `--tl-space-md`), para o pé do cartão ficar acima da pill.
- Abaixo de `64rem` de viewport (limiar `token-pendente`, sem token de
  breakpoint no design) o painel sai do fluxo e vira sobreposição fixa, com
  recuo à direita, largura limitada pela viewport e fim acima do reprodutor. O
  cartão é o mesmo nas duas larguras; só o posicionamento muda.
- A lista nasce de `queue.get`; enquanto aberto, `queue.changed` recarrega a
  mesma consulta. O shell traduz o evento para `talune://queue-changed` com
  `length` e `index`, sem JSON cru.
- `queue.get` só devolve ids. Título, artista, capa e álbum vêm de `track` por
  id, por meio do comando existente `queue_track`. `TrackRef` ganhou
  `durationMs`, mas a lista não exibe duração. `ItemFila` ganhou `artistaId`
  (de `TrackRef.artistId`) para a ação "Ir para o artista". `QueueView` ganhou
  `sourceKind`, `sourceItemType` e `sourceItemId` para o cabeçalho mostrar a
  origem sem inferir campo.
- A faixa atual e as próximas continuam derivadas do snapshot por `index`. O
  histórico vem de `library_history` e não do snapshot: inclui execuções fora da
  fila atual e repete a mesma faixa quando ela tocou mais de uma vez. A página
  recebida, mais nova primeiro, é exibida na ordem inversa, da mais antiga para a
  mais recente, imediatamente acima da atual. `playId` é a chave estável da linha.
- Seções, de cima para baixo:
  1. **Histórico**: execuções devolvidas por `library.history`. Só aparece quando há;
  2. **Tocando agora**: a faixa atual (`aria-current="true"`);
  3. **A seguir**: faixas de índice maior que o atual.
- Ao abrir, a fila e a primeira página do histórico carregam em paralelo. Rolar a
  área para o topo chama `library_history` com o `next_cursor` opaco e acrescenta
  a página mais antiga no início, compensando `scrollHeight` para não saltar a
  posição visual. Ausência de cursor encerra a paginação. O evento
  `talune://library-history-changed` recarrega só a primeira página do histórico,
  sem repetir `queue.get`.
- Ao abrir o painel (clique, atalho ou preferência gravada) e terminar a
  primeira carga, a seção "Tocando agora" rola para o topo da área de rolagem
  (`rolarAreaParaOTopo`, que só escreve o `scrollTop` da própria área). `FilaPainel.aguardandoPosicionamento`
  pede a rolagem e `confirmarPosicionamento()` a libera; recarregar por
  `queue.changed` não rola de novo. O trecho "atual + próximas" tem altura
  mínima igual à da área (`container-type: size`, `100cqb`), para a atual poder
  chegar ao topo mesmo com poucas próximas.
- Cada linha mostra capa, título e artista, sem duração e sem número de
  posição. As execuções do histórico usam o molde local de capa estática
  (`MOLDE_DE_CAPA_LOCAL`), porque `library.history` não devolve molde — sem
  ele, `urlDaCapa` devolve nulo e a seção inteira ficava sem imagem. Na fila atual, clicar envia `queue_play_list` (`play { tracks, index }`)
  com a ordem atual e o índice. No histórico, clicar envia `queue_play` só com o
  `trackId` da execução; `playId` identifica a linha, não a intenção de tocar.
- Cada linha tem um botão `Mais ações para <faixa>` com o glifo
  `bx-dots-horizontal-rounded` (`Icone` `reticencias-arredondadas`; o nome
  `reticencias` continua em `bx-dots-horizontal`). O botão abre o
  `MenuContexto` existente, ancorado no botão. Só entram ações com comando:
  - Tocar agora (próximas): `queue_play_list`; Tocar de novo (histórico):
    `queue_play`;
  - Mover para cima e Mover para baixo (próximas): `queue_set`;
  - Remover da fila (próximas): `queue_set`;
  - Ir para o álbum e Ir para o artista: navegação por rota, só com o id
    presente.
  O histórico não oferece mover nem remover, pois suas execuções não são posições
  do snapshot. A faixa atual só oferece navegação. Sem álbum e sem artista, ela
  fica sem botão. A wire 1.20 não devolve `artist_id` no histórico; por isso a
  ação de artista fica ausente nessas linhas em vez de inferir id pelo nome (R8).
  O link do álbum (chevron) continua ao lado do botão quando `albumId` existe.
- Reordenar as próximas usa `queue_set` com `tracks` (nova ordem), `index`
  (o mesmo índice atual) e `source` (a do último `queue.get`). A UI só calcula a
  ordem pedida pelo usuário (`moverNasProximas`, `removerDaFila` em
  `src/lib/fila/reordenarFila.ts`); depois do `queue_set` recarrega `queue.get`
  e exibe o que o core devolveu, sem manter cópia própria. A faixa atual e o
  histórico não são arrastáveis nem aceitam soltura. Como o `queue.set` não
  reinicia a faixa que já toca, a reprodução continua.
- Arrastar com mouse ou caneta usa pointer events com `setPointerCapture`, não
  HTML5 DnD: o WebView2 com `dragDropEnabled` do Tauri intercepta o arrastar
  HTML5. O arrasto começa depois de poucos pixels de deslocamento, para o clique
  continuar tocando a faixa; depois de arrastar, o clique seguinte é descartado.
  A linha de destino vem da posição vertical do ponteiro contra o centro de cada
  próxima (`fendaDaSoltura`); um traço de acento (`data-soltura`) marca antes ou
  depois da linha, a linha arrastada fica atenuada e não há indicador quando a
  soltura não muda nada. A área rola perto da borda enquanto o ponteiro se move.
  Esc cancela o arrasto (e não fecha o painel). Se a faixa atual mudou durante o
  arrasto, a soltura é descartada. Toque (`pointerType: touch`) não arrasta, para
  não brigar com a rolagem.
- Teclado: na linha de uma próxima, Alt+↑ e Alt+↓ movem uma posição. A linha
  anuncia `aria-keyshortcuts` e `aria-describedby` com a instrução. O foco volta
  para a linha movida (`data-fila-indice`). O resultado ("<faixa> movida para a
  posição N de M em A seguir" ou "<faixa> removida da fila") é anunciado numa
  região `aria-live="polite"` própria, depois da resposta do core. Os botões das
  linhas usam `aria-disabled` enquanto ocupados, para não perder o foco.
- Alternativa sem arrastar (WCAG 2.2, 2.5.7): Mover para cima e Mover para baixo
  no menu de ações.
- "Limpar fila" chama `queue_set` com `[]` e índice `0`, depois do diálogo de
  confirmação do mock: consequência explícita, Cancelar com foco inicial, Esc e
  foco devolvido ao gatilho. Confirmada a limpeza, o painel fecha direto
  (`FilaPainel.fechar()`, que grava `talune.fila-aberta` como `false`) e não
  recarrega a lista. Se o comando falhar, o painel continua aberto com o erro.
- "Salvar como playlist" fica fora porque o contrato não tem método (R8).
- O painel é `<aside aria-label="Fila de reprodução">`, dentro de um `div.coluna`
  que é quem ocupa a célula do grid. Como não é modal, não
  tem backdrop, não prende o foco e não intercepta clique fora. A ordem de
  tabulação é a natural do documento. Esc fecha somente quando o foco está
  dentro do painel; o atalho e o botão continuam alternando de qualquer lugar.
  `aria-live="polite"` anuncia a faixa atual.
- O estado aberto/fechado é preferência local de layout, gravada em
  `talune.fila-aberta`, no mesmo padrão do rail. Ao iniciar com a preferência
  aberta, o painel carrega a fila.
- A abertura desliza da borda direita com `transform` e `opacity`, igual nos
  modos ancorado e sobreposto, só sob `prefers-reduced-motion: no-preference`
  (seção 9). O indicador de soltura não anima; as transições de cor ficam no
  mesmo bloco.

## 4. Comportamento esperado

- Abrir pelo botão Fila do player ou por Ctrl+Shift+F; o botão fica pressionado
  enquanto o painel está aberto. A preferência aberta sobrevive ao reinício.
- Fechar pelo botão, pelo atalho ou por Esc com o foco dentro do painel.
- Cabeçalho: "Fila", contagem no singular/plural e origem no formato
  "Tipo · Título" quando `QueueSource` vier preenchido.
- Faixa atual destacada com `aria-current="true"`; cada item mostra capa, título
  e artista.
- O link do álbum abre `#/detail/{albumId}?tipo=album&faixa={trackId}` quando
  `albumId` existe.
- Fila vazia mostra o estado vazio e não mostra "Limpar fila".
- Falha de `queue.get` vira mensagem no painel; falha de metadado de uma faixa
  não derruba a lista, o item cai no id. Falha de `queue_set` ao reordenar ou
  remover vira mensagem no painel e a lista continua a que o core devolver.

## 5. Histórico além da fila atual

Resolvido pela wire 1.20. `FilaPainel.historico` deixou de ser
`entradas.slice(0, indice)` e passou a projetar as execuções de
`library.history`; `atual` e `proximas` continuam no snapshot. O shell expõe os
comandos 1:1 `library_history` e `library_recent_albums`, devolve vazio no fake e
reemite `library.historyChanged` no Windows e na ponte do macOS. A assinatura do
pipe inclui a família `library`, e o `hello` anuncia `ProtocolVersion::CURRENT`
(minor 20), sem limiar paralelo no cliente.

## 6. Limites conhecidos

- Reordenar e remover passam por `queue.set`, que descarta a ordem original
  guardada para o unshuffle. Depois de reordenar uma fila embaralhada, "ordem
  original" deixa de existir. Um método `queue.move` e `queue.remove` no core
  resolveria isso e a corrida abaixo.
- `queue.set` não tem comparação-e-troca. Se a fila mudar no core entre o
  `queue.get` exibido e o envio (por exemplo, a faixa termina), a UI reenvia a
  lista que viu. O arrasto descarta a soltura quando o índice atual mudou; o
  teclado e o menu só conferem o índice e a faixa da linha.
- Toque não arrasta; no toque a alternativa é o menu.
- Com poucas próximas e a rolagem no limite, a faixa atual alinha ao topo graças
  ao trecho de altura mínima, mas a rolagem automática perto da borda só reage
  ao movimento do ponteiro, não ao ponteiro parado.
- `queue_play_list` ao pular não recebe `source`; o core devolve a fila seguinte
  sem origem.
- Não validado com o app Tauri em execução: foco com teclado no WebView2 e no
  WKWebView, a transição entre painel ancorado e sobreposto, a paginação real do
  histórico e a fluidez da animação de entrada (seção 9). O histórico não tem ação de artista enquanto a wire não devolver seu id.

## 7. Testes

- `src/lib/fila/reordenarFila.test.ts`: mover, remover, recusas e conversão de
  soltura em índice final.
- `src/lib/fila/filaPainel.test.ts`: carga, cache de metadado, pular, limpar
  (fecha o painel e grava fechado), erro, `queue.changed`, descarte de resposta
  atrasada, seções, chaves estáveis, posicionamento, mover e remover (ordem,
  índice, origem, aviso, recusas, concorrência, erro) e rótulos; histórico do core
  em ordem de exibição, cursor, evento, toque por `trackId` e desinscrição.
- `src/lib/fila/atalhoFila.test.ts`: Ctrl/Cmd+Shift+F e recusas.
- `src/lib/fila/focoPainel.test.ts`: foco dentro/fora do painel para o Esc.
- `src/components/fila/menuFaixa.test.ts`: ações do menu por tipo de linha e
  rotas de álbum e artista.
- `src/lib/fila/posicionarFila.test.ts`: a rolagem inicial soma a distância do
  alvo ao `scrollTop` da área e não toca ancestral.
- `src/styles/camadas.test.ts`: escala de camadas, reprodutor acima da fila
  sobreposta, fila acima do conteúdo, aside ancorado sem camada, ordem no DOM e
  nenhum `z-index` numérico na casca, na fila e no popup do player.
- `src/components/fila/PainelFila.test.ts`: `aside` ancorado na terceira coluna
  (`div.coluna` com `overflow: clip`, `grid-column: 3`, `--fila-linha`) e
  sobreposição fixa só abaixo de `64rem`, sem `scrollIntoView`, com rótulo, seções na ordem, sem
  duração e sem posição, botão de ações com o glifo novo, atalho de teclado,
  `aria-live`, vazio, confirmação, sem borda, e tripwires contra modal,
  backdrop, foco preso, HTML5 DnD e cópia própria da fila. Trava da animação:
  só `transform` e `opacity` nos `@keyframes`, uma animação em um elemento,
  `animation` só dentro de `no-preference`, sem `backdrop-filter`, `filter` nem
  `will-change`, transições só de cor e `contain: layout style` no painel e na
  linha.
- `src/components/Icone.test.ts`: glifo `bx-dots-horizontal-rounded`.
- `src/lib/ipc/navegador/respostas.test.ts`: o mock de `queue_set` devolve a
  ordem pedida e só zera a posição quando a faixa atual muda.
- `src-tauri/src/engine.rs`: `queue_view_of` com origem e `durationMs`, e
  `queue_changed_of`.

## 8. Fora desta fatia

- Salvar a fila como playlist.
- Métodos `queue.move` e `queue.remove` no core.
- `artist_id` no histórico, que exigiria mudança de contrato.
- Preservar `QueueSource` depois de pular: o comando `queue_play_list` não
  recebe `source`, então o core devolve a fila seguinte sem origem.
- Validar foco com teclado no WebView2, foco na janela nativa e os dois modos
  (aside largo e sobreposição estreita) com o app em execução.
- Virtualizar a lista e adiar a montagem das linhas até o fim da animação.

## 9. Animação de entrada

Data: 2026-11-10. Origem: abertura do painel travando num Mac M4 Pro.

### Causa

`@keyframes abrir-fila` animava `inline-size` de `0` até o token. O painel ocupa
a coluna `auto` do grid do shell (`.casca`), então cada frame mudava a largura
da coluna e disparava layout do conteúdo da rota (a coluna `1fr` se redimensiona
com ela) e de todas as linhas do painel. No modo sobreposto o keyframe era
`translate`, que não tinha esse custo, mas era uma segunda animação a manter.
Não há `backdrop-filter`, `filter`, `will-change` nem sombra animada no painel.

### Decisão

- O painel entra por `transform: translateX(100%)` e `opacity: 0` até o estado
  final, com `--tl-motion-base` e `--tl-motion-easing-standard`. Uma só animação
  para os dois modos.
- A coluna do grid assume a largura final no primeiro frame. O conteúdo da rota
  refaz o layout uma vez, na abertura, e não a cada frame. Nesses 200 ms a faixa
  do painel mostra o fundo do app e o painel desliza sobre ela.
- CSS `@keyframes` em vez de WAAPI (`element.animate`). As duas formas rodam no
  compositor quando só `transform` e `opacity` mudam, então o custo por frame é
  o mesmo. WAAPI exigiria anexo em JS, leitura de `matchMedia` para respeitar
  `prefers-reduced-motion` e teste de comportamento em vez de teste do CSS. Sem
  ganho que pague isso, e sem dependência nova.
- `contain: layout style` no `aside` e em cada `li`: o carregamento da lista
  (metadado por faixa, histórico, capas) e a troca de estado de uma linha não
  invalidam o layout do shell nem das outras linhas.
- `content-visibility: auto` na linha ficou fora: ele implica `contain: paint`, e
  o indicador de soltura (`::before` com `inset` negativo) passaria a ser
  cortado. Virtualizar não faz parte desta fatia.
- Com `prefers-reduced-motion: reduce` não há animação; o painel aparece por
  corte.

### Medida sem o app

Mesmo parser dos `@keyframes` do `<style>` aplicado ao `HEAD` e ao arquivo
atual:

| | `HEAD` | atual |
| --- | --- | --- |
| `@keyframes` | 2 | 1 |
| propriedades animadas | `inline-size` (ancorado), `translate` (sobreposto) | `transform`, `opacity` |
| propriedade que dispara layout | `inline-size` | nenhuma |
| `backdrop-filter`, `filter`, `will-change` | 0 | 0 |
| declarações `contain` | 0 | 2 (`.fila`, `.item`) |

Nós com layout por frame durante a entrada: antes, o `aside` com todas as
linhas montadas e a coluna de conteúdo inteira; agora, nenhum. Medida de frame
não foi feita: não há app rodando neste ambiente.

### Como validar no Mac real

1. `npm run tauri dev` no Mac, com uma fila longa (50 faixas ou mais) e capas.
2. Safari/Web Inspector do WKWebView: Timelines › Layout & Rendering e
   gravar enquanto abre o painel pelo botão Fila e por Ctrl+Shift+F. Esperado:
   uma entrada de layout no início, nenhuma durante os 200 ms, e nenhuma
   entrada de paint repetida do `aside`. Em Chrome, `npm run dev` com DevTools ›
   Rendering › Frame Rendering Stats e Paint flashing mostra o mesmo.
3. Com Layers aberto no Web Inspector, o `aside` deve aparecer como camada
   composta durante a animação.
4. Repetir com a janela estreita (`< 64rem`, painel sobreposto) e com Reduzir
   movimento ligado em Ajustes do Sistema › Acessibilidade › Tela: o painel deve
   aparecer sem deslizar.
5. Se ainda houver engasgo, o próximo suspeito é a montagem das linhas e o
   decode das capas quando `queue.get` e `library.history` respondem no meio da
   animação; a alavanca é adiar a lista até `animationend` ou virtualizar.

## 10. Revisão de 2026-11-11: sobreposição fixa (superada pela seção 11)

Sem lag desde a correção da seção 9, mas com solavanco ao abrir: a coluna do
grid assumia a largura final no primeiro frame, então o conteúdo da rota
refazia o layout uma vez na abertura (a sidebar parecia empurrada para a
esquerda e depois voltava). A decisão é não mexer mais no grid: a casca volta
a duas colunas e o painel vira sobreposição fixa nos dois modos, deslizando
por cima com o mesmo `transform`/`opacity` da seção 9. Abrir ou fechar a fila
não move mais nenhuma coluna; a animação continua só com `transform` e
`opacity`, sem animação com `prefers-reduced-motion: reduce`, e sem
`backdrop-filter`, `filter` ou `will-change`. Testes em `PainelFila.test.ts`
(base fixa sem `grid-column`, casca com duas colunas) e `App.test.ts` travam
a forma.

## 11. Revisão de 2026-11-10: aside ancorado sem solavanco e popup acima da fila

Decisão do dono: a fila volta a ser aside (reserva espaço, rota ao lado, acima
do player), sem o solavanco da seção 10 e sem o lag da seção 9; e o popup de
volume deixa de ficar atrás dela.

### Causa do solavanco (revisada)

A seção 10 atribuía o solavanco à coluna assumir a largura final no primeiro
frame. O que empurrava o rail era outra coisa, lida no código (não observada em
runtime): o painel entra em `translateX(100%)`, fora da caixa da `.casca`
(`overflow: hidden`, que continua rolável por script), e a rolagem inicial usava
`scrollIntoView({ block: 'start' })`, cujo eixo inline é `nearest`. O navegador
rolava a `.casca` na horizontal para revelar o painel; o rail ia para a
esquerda e voltava quando a animação terminava e o `scrollLeft` era limitado de
novo. Reflow da rota na abertura existe e é único; não move o rail.

### Estratégia

- **Reservar só enquanto aberto.** Com a fila fechada o `div.coluna` não existe
  (`{#if fila.aberta}`), a terceira coluna `auto` mede `0` e a rota usa a
  largura toda. Com a fila aberta a coluna assume a largura final do token no
  primeiro frame; a rota refaz o layout uma vez e a animação não o repete.
- **Recorte estrutural.** `div.coluna` tem `overflow: clip`: o painel fora da
  caixa fica invisível até deslizar e, por ser `clip` e não `hidden`, não é
  contêiner de rolagem nem soma ao overflow rolável da `.casca`. Nada que
  acontece dentro da coluna consegue deslocar o rail.
- **Rolagem escopada.** `rolarAreaParaOTopo` (`src/lib/fila/posicionarFila.ts`)
  escreve só o `scrollTop` de `[data-fila-rolagem]`; nenhum `scrollIntoView` no
  painel, então nenhum ancestral rola.
- **Sem lag.** A animação segue só `transform` e `opacity` (seção 9), `contain:
  layout style` no `aside` e na linha, e nada animado com
  `prefers-reduced-motion: reduce`. Não há `backdrop-filter`, `filter` nem
  `will-change`.
- **Linha e topo.** `--fila-linha` (1; 2 com a barra de título do Windows) põe a
  coluna na linha do conteúdo. No macOS a faixa de arrasto cobre o topo da janela
  e interceptaria o botão Fechar; a casca define `--recuo-topo-fila` e a coluna
  começa abaixo dela.
- **Pill.** O reprodutor flutuante fica na coluna do conteúdo, então o aside
  desce até o fim da janela ao lado dele; a pill reduz de largura com o
  container query existente.

Alternativas avaliadas e recusadas:

| Alternativa | Motivo |
| --- | --- |
| Coluna sempre reservada, inclusive fechada | a rota perderia `21.875rem` com a fila fechada |
| Aside fora do fluxo na entrada e coluna só no `animationend` | exige estado em JS e `animationend` (não dispara com `reduce` nem com a aba oculta); o reflow único só mudaria de lugar, para depois de o painel já estar sobre a rota |
| Animar `inline-size` ou `grid-template-columns` | layout por frame (causa do lag da seção 9) |

### Abaixo de `64rem` (sobreposição)

Somente nessa faixa o `aside` vira `position: fixed` (saí do fluxo, a coluna
mede `0`), com recuo, raio, sombra e fim acima do reprodutor
(`--reprodutor-altura`). Acima do limiar nenhuma dessas propriedades existe.
A animação é a mesma nos dois modos.

### Escala de camadas

Sem número solto: tokens `--tl-z-*` do design, travados por
`src/styles/camadas.test.ts`.

| Camada | Token | Quem |
| --- | --- | --- |
| 0 | `--tl-z-content` | rota, rail |
| 10 | `--tl-z-sticky` | `BarraNav` e fila sobreposta (empate resolvido pela ordem no DOM: a fila vem depois do conteúdo) |
| 100 | `--tl-z-overlay` | reprodutor (`.reprodutor`), e dentro dele o popup de volume e a folha de qualidade; toggle do rail no macOS |
| 200 | `--tl-z-sheet` | reservada |
| 300 | `--tl-z-dialog` | diálogos |
| 400 | `--tl-z-toast` | avisos |

Causa do popup atrás: o popup vive dentro do contexto de empilhamento do
reprodutor (`sticky`, 10), e a fila sobreposta estava em `overlay` (100) no
nível da casca, então cobria o reprodutor inteiro. Agora o reprodutor sobe para
`overlay` e a fila sobreposta desce para `sticky`: popup do player > fila >
conteúdo. No modo ancorado a fila não declara camada (está no fluxo), então o
popup também a cobre ali. O menu de contexto e o diálogo não mudam: o menu usa
top layer e o diálogo, `dialog`.

### Medida sem o app

| | seção 9 (aside na coluna, `inline-size`) | atual |
| --- | --- | --- |
| `@keyframes` | 1 | 1 |
| propriedades animadas | `transform`, `opacity` | `transform`, `opacity` |
| propriedade animada que dispara layout | nenhuma | nenhuma |
| reflows da rota na abertura | 1 | 1 |
| `scrollIntoView` no painel | 1 | 0 |
| ancestral que pode rolar por causa do painel | `.casca` | nenhum (`overflow: clip`) |
| `backdrop-filter`, `filter`, `will-change` | 0 | 0 |

A tabela conta o que o código declara. Tempo de frame não foi medido: não há app
rodando neste ambiente.

### Como validar no Mac real

1. `npm run tauri dev`, com fila longa (50 faixas ou mais) e capas.
2. Abrir e fechar a fila pelo botão e por Ctrl+Shift+F, janela larga: o rail
   não pode se mexer em nenhum frame; a rota refaz o layout uma vez e o painel
   desliza da direita sem cobrir a rota depois de parar. Fechar devolve a
   largura inteira à rota.
3. Web Inspector › Timelines › Layout & Rendering durante a abertura: uma
   entrada de layout no início, nenhuma nos 200 ms. Layers mostra o `aside`
   composto.
4. Com a fila aberta e a faixa atual rolada ao topo, conferir que o rail, o
   cabeçalho da rota e a barra não têm deslocamento horizontal.
5. Abrir o popup de volume (barra compacta e pill, janela estreita para o
   painel vertical) com a fila aberta, nos dois modos: o popup tem de ficar
   inteiro acima da fila.
6. Janela abaixo de `64rem` (sobreposição): fila por cima da rota, acima da
   `BarraNav`, abaixo do reprodutor e do popup; com a pill, o painel termina
   acima dela.
7. No macOS, o botão Fechar do cabeçalho responde em toda a altura (a faixa de
   arrasto não o cobre). Repetir no Windows com a barra de título própria.
8. Reduzir movimento ligado: o painel aparece sem deslizar.

## 12. Revisão de 2026-11-16: fila única e cartão solto

### Causa

Havia duas listas para a mesma fila: o `aside` da barra e uma `FilaEmbutida`
dentro da tela "Tocando agora". As duas liam o mesmo store, mas renderizavam em
ordens diferentes (o embutido era um recorte próprio, sem as mesmas seções), e o
usuário via duas filas discordando. O ícone da fila na barra também andava: ele
ficava antes do selo de qualidade na `PlayerBar` e antes do selo na `PlayerPill`,
e o selo muda de largura conforme o rótulo chega.

### Decisão

- `FilaEmbutida.svelte` foi removido, junto com `exibir()`/`ocultarExibicao()` do
  `FilaPainel`, que existiam só para a segunda vista. `aberta` passa a ser a
  única condição de atividade do store.
- A tela "Tocando agora" perde as abas de conteúdo e a lista embutida. O cabeçalho
  fica com a pílula `Letras` (desabilitada até existir) e um botão de fila que
  alterna o `aside` sem fechar a tela — a única fila do produto.
- O ícone da fila é o último controle da lateral nos dois modos de player: na
  `PlayerBar`, depois do selo; na pill, depois da âncora do selo. Como a lateral
  alinha ao fim, o ícone fica preso à borda direita e não anda com a largura do
  selo.
- O `aside` vira cartão em qualquer largura: borda hairline, raio, fundo
  misturado e `--tl-elevation-3`. A coluna recua `--tl-space-sm` da borda da
  janela e, na variante flutuante, `--fila-recuo-inferior` do pé. A entrada
  desliza `--tl-space-xxl` da direita, em vez de 100% da própria largura.
- Abaixo de `64rem` o cartão só muda de posicionamento (fixo, recuado
  `--tl-space-lg`, camada `sticky`); raio, fundo e sombra deixam de ser
  declaração da sobreposição e passam a ser do cartão.

### Efeito

Uma fila, uma ordem (histórico, faixa atual, próximas) e um lugar para abrir. A
página continua com a largura reservada porque o `aside` segue na terceira coluna
do grid, como no TIDAL.

### Testes

`PainelFila.test.ts` cobre o cartão (borda, raio, elevação), o recuo da coluna e
o passo da animação; `TocandoAgora.test.ts` cobre a ausência de fila própria e o
botão que abre o `aside`; `PlayerBar.test.ts` e `PlayerPill.test.ts` travam a
ordem da lateral com a fila na ponta.

## 13. Revisão de 2026-11-16: fila e letras na posição do TIDAL

### Referência

No TIDAL, "Tocando agora" cobre a janela acima da barra do player e a fila é um
painel flutuante que fica **por cima** da tela, no mesmo lugar em que a coluna de
abas (Faixas semelhantes, Créditos, Letra) escreve. O tidalfast mede isso em
`ui/now_playing.rs`: com a fila aberta, a área da capa termina em
`queue::floating_rect(...).left() - 8` e a capa recentraliza no que sobra; as
pílulas ficam no alto à direita (`rect.right() - 22`, 15 abaixo da barra de
título, 30 de altura).

### Decisão

- A coluna da fila sobe para `--tl-z-dialog` (a tela cheia vive em
  `--tl-z-sheet`), então o cartão continua visível e clicável enquanto
  "Tocando agora" está aberto — sem fechar a tela para ver a fila.
- O `.reprodutor` também passa a viver em `--tl-z-dialog`: empate resolvido pela
  ordem no DOM (o reprodutor vem depois do `PainelFila` no `App`), então a barra
  e o popup de volume continuam acima do painel em qualquer variante.
- A barra ocupa a largura da janela nas duas variantes (`grid-column: 1 / -1`).
  Antes, na variante flutuante, ela vivia só na coluna do conteúdo: abrir a fila
  estreitava a coluna e o player deslizava. No tidalfast a barra é largura cheia
  (`player_bar::reserved_height`) e o painel fica acima dela, nunca ao lado.
- A capa segue a fórmula da referência (`place()`): lado =
  `min(--tl-size-now-playing-cover, 63% da altura livre, 100% da caixa)`, com
  `--altura-miolo` descontando barra de título, barra do player e os respiros dos
  dois lados. É isso que impede capa gigante e rolagem em janela pequena. Com a
  fila aberta, o `padding-inline-end` do painel já encolhe a caixa, então a capa
  recentraliza à esquerda sem outra fórmula.
- A camada recorta (`overflow: clip`) em vez de rolar. Antes, cada declaração do
  `grid-template-columns` precisava ser válida: `max(var(--tl-space-none), …)` e
  `calc(50vi - var(--tl-space-none))` misturavam número e comprimento dentro de
  `min()` e o navegador descartava a declaração inteira, sobrando uma coluna só e
  uma capa de largura total. A regra agora não mistura tipos — medição no Edge
  headless em 1530×845: capa 321 (antes 1162), duas colunas, `clientWidth` igual
  ao `offsetWidth` (sem barra).
- Com a fila aberta, o `.painel` da tela cheia ganha
  `padding-inline-end: calc(var(--tl-size-queue-panel) + var(--tl-space-xl))`
  (`data-fila`), o equivalente ao `page_reserve` da referência: a capa e o texto
  recentralizam à esquerda do painel, que nunca cobre o conteúdo.
- O cabeçalho da tela cheia volta a ter abas, na posição do TIDAL: a pílula
  `Letras` (desabilitada até o contrato entregar letra) e um botão de fila com
  `aria-pressed` que alterna o painel. Sem `role="tablist"` enquanto houver uma
  única pílula sem painel.
- Teclado: com o painel aberto, o Tab do diálogo passa a alcançar os focáveis do
  `aside` (`[data-fila-painel]`); o Esc só fecha a tela cheia quando o foco está
  dentro do diálogo, então Esc dentro da fila fecha a fila.

### Testes

`camadas.test.ts` passa a exigir `dialog` na coluna da fila e no reprodutor, com
o reprodutor depois no DOM; `App.test.ts` repete a ordem;
`PainelFila.test.ts` cobre a camada na coluna (e a ausência dela na
sobreposição); `TocandoAgora.test.ts` cobre a pílula Letras, o botão de fila com
`aria-pressed`, o `data-fila` no painel e o Tab alcançando `[data-fila-painel]`.
