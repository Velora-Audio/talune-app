# Painel lateral da fila

Data: 2026-11-09. Branch: `fix/fila-aside`. Repositório: `talune-client`.

Status: implementado no cliente. Sem método novo no contrato.

## 1. Problema e impacto

O botão Fila da barra do player estava desabilitado e a rota `/queue` era um
placeholder. O usuário não via a ordem da fila, a faixa atual nem a origem, e
não conseguia pular para uma faixa específica nem limpar a fila sem parar a
reprodução.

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
- não existe método de mover uma faixa dentro da fila.

`talune-engine-dispatch` confirma que `queue.set` com `tracks` vazio limpa a
fila e para a reprodução (`talune-player::set_queue`).

## 3. Decisão

- O painel é um `aside` ancorado no layout, na terceira coluna do grid do
  shell, à direita do conteúdo e acima da barra do player. Como o rail da
  esquerda, ele ocupa a altura disponível e empurra/encolhe o conteúdo
  principal; não é sobreposição flutuante em janela larga. A largura vem do
  token `size.queuePanel` (`--tl-size-queue-panel`).
- Abaixo de `64rem` de viewport (limiar `token-pendente`, sem token de
  breakpoint no design) o painel vira sobreposição ancorada à direita, com a
  mesma largura limitada pela viewport, acima da barra do player. A escolha
  existe para não esmagar o conteúdo principal em janela estreita.
- A lista nasce de `queue.get`; enquanto aberto, `queue.changed` recarrega a
  mesma consulta. O shell traduz o evento para `talune://queue-changed` com
  `length` e `index`, sem JSON cru.
- `queue.get` só devolve ids. Título, artista, capa, álbum e duração vêm de
  `track` por id, por meio do comando existente `queue_track`. `TrackRef` ganhou
  `durationMs`; `QueueView` ganhou `sourceKind`, `sourceItemType` e
  `sourceItemId` para o cabeçalho mostrar a origem sem inferir campo.
- Clicar numa faixa envia `queue_play_list` (`play { tracks, index }`) com a
  ordem atual da fila e o índice do item. Não há arrastar: `queue.set` substitui
  a fila inteira e o dispatch reinicia a ordem original e o shuffle, então mover
  por `queue.set` apagaria o unshuffle. Sem método de mover no contrato, o
  controle não aparece (R8).
- "Limpar fila" chama `queue_set` com `[]` e índice `0`, depois do diálogo de
  confirmação do mock: consequência explícita, Cancelar com foco inicial,
  Esc e foco devolvido ao gatilho.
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
  sobreposto, só sob `prefers-reduced-motion: no-preference`.

## 4. Comportamento esperado

- Abrir pelo botão Fila do player ou por Ctrl+Shift+F; o botão fica pressionado
  enquanto o painel está aberto. A preferência aberta sobrevive ao reinício.
- Fechar pelo botão, pelo atalho ou por Esc com o foco dentro do painel.
- Cabeçalho: "Fila", contagem no singular/plural e origem no formato
  "Tipo · Título" quando `QueueSource` vier preenchido.
- Faixa atual destacada com `aria-current="true"`; cada item mostra posição,
  capa, título, artista e duração.
- Título abre o álbum em `#/detail/{albumId}?tipo=album&faixa={trackId}`
  quando `albumId` existe.
- Fila vazia mostra o estado vazio e não mostra "Limpar fila".
- Falha de `queue.get` vira mensagem no painel; falha de metadado de uma faixa
  não derruba a lista, o item cai no id.

## 5. Testes

- `src/lib/fila/filaPainel.test.ts`: carga, cache de metadado, pular, limpar,
  erro, `queue.changed`, descarte de resposta atrasada e rótulos.
- `src/lib/fila/atalhoFila.test.ts`: Ctrl/Cmd+Shift+F e recusas.
- `src/lib/fila/focoPainel.test.ts`: foco dentro/fora do painel para o Esc.
- `src/components/fila/PainelFila.test.ts`: `aside` com rótulo, cabeçalho,
  origem, lista, link do álbum, faixa atual, `aria-live`, vazio, confirmação e
  tripwires contra modal, backdrop e foco preso.
- `src-tauri/src/engine.rs`: `queue_view_of` com origem e `durationMs`, e
  `queue_changed_of`.

## 6. Fora desta fatia

- Reordenar por arrastar.
- Salvar a fila como playlist.
- Preservar `QueueSource` depois de pular: o comando `queue_play_list` não
  recebe `source`, então o core devolve a fila seguinte sem origem.
- Validar foco com teclado no WebView2, foco na janela nativa e a transição
  entre painel ancorado e sobreposto com o app em execução.
