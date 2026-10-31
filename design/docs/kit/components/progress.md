# Progresso

## Anatomia

Trilho de 4 px, preenchimento em `accent`, botão de arraste de 12 px. Tempos
à esquerda e à direita em `numeric` e `textSecondary`.

Em mobile, o trilho tem área de toque de 24.

## Tamanhos

| Medida | Desktop | Mobile |
| --- | --- | --- |
| trilho | 4 | 4 |
| botão | 12 | 16 |
| área de toque | 16 | 24 |
| largura | flexível | total menos 32 |

## Tokens

`color.accent`, `color.surfaceOverlay`, `color.textSecondary`,
`type.styles.numeric`, `motion.fast`, `size.focusRing`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | progresso atual |
| hover | botão aparece; trilho cresce para 6 |
| dragging | tempo segue o ponteiro; playback não salta até soltar |
| focus | anel no botão |
| disabled | sem interação, trilho em `textMuted` |
| buffering | trecho carregado em `surfaceOverlay` mais claro |

## Comportamento

- Clique posiciona; arraste faz seek contínuo.
- Ao soltar, o tempo é confirmado pelo engine; a UI não inventa posição.
- Seek ausente no protocolo mantém o controle visível, mas desabilitado.

## Acessibilidade

- Slider acessível com valor atual, mínimo e máximo.
- Setas esquerda e direita movem 5 s; Shift move 30 s.
- Tempo é anunciado em minutos e segundos.
