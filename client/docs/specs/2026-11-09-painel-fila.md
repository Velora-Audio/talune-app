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

- O painel é um `aside` ancorado no layout, na terceira coluna do grid do
  shell, à direita do conteúdo. Como o rail da esquerda, ele ocupa a altura da
  linha e empurra/encolhe o conteúdo principal; não é sobreposição flutuante em
  janela larga. A largura vem do token `size.queuePanel`
  (`--tl-size-queue-panel`). O painel não tem borda própria.
- A altura termina onde a linha do grid termina. A barra do player compacta tem
  linha própria abaixo (ver
  [2026-11-09-player-pill.md](2026-11-09-player-pill.md), seção 11); o painel
  não usa margem nem variável para fugir da barra.
- Abaixo de `64rem` de viewport (limiar `token-pendente`, sem token de
  breakpoint no design) o painel vira sobreposição ancorada à direita, acima do
  player (`inset-block-end` com a altura medida do reprodutor), com a mesma
  largura limitada pela viewport e sem borda.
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
  (`scrollIntoView({ block: 'start' })`). `FilaPainel.aguardandoPosicionamento`
  pede a rolagem e `confirmarPosicionamento()` a libera; recarregar por
  `queue.changed` não rola de novo. O trecho "atual + próximas" tem altura
  mínima igual à da área (`container-type: size`, `100cqb`), para a atual poder
  chegar ao topo mesmo com poucas próximas.
- Cada linha mostra capa, título e artista, sem duração e sem número de
  posição. Na fila atual, clicar envia `queue_play_list` (`play { tracks, index }`)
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
- O painel é `<aside aria-label="Fila de reprodução">`. Como não é modal, não
  tem backdrop, não prende o foco e não intercepta clique fora. A ordem de
  tabulação é a natural do documento. Esc fecha somente quando o foco está
  dentro do painel; o atalho e o botão continuam alternando de qualquer lugar.
  `aria-live="polite"` anuncia a faixa atual.
- O estado aberto/fechado é preferência local de layout, gravada em
  `talune.fila-aberta`, no mesmo padrão do rail. Ao iniciar com a preferência
  aberta, o painel carrega a fila.
- A abertura anima a largura no modo ancorado e o deslocamento no modo
  sobreposto, só sob `prefers-reduced-motion: no-preference`. O indicador de
  soltura não anima; as transições de cor ficam no mesmo bloco.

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
  WKWebView, a transição entre painel ancorado e sobreposto, e a paginação real do
  histórico. O histórico não tem ação de artista enquanto a wire não devolver seu id.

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
- `src/components/fila/PainelFila.test.ts`: `aside` com rótulo, seções na ordem,
  sem duração e sem posição, botão de ações com o glifo novo, atalho de
  teclado, `aria-live`, vazio, confirmação, sem borda, e tripwires contra modal,
  backdrop, foco preso, HTML5 DnD e cópia própria da fila.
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
- Validar foco com teclado no WebView2, foco na janela nativa e a transição
  entre painel ancorado e sobreposto com o app em execução.
