# Fila

## Anatomia

Cabeçalho com título e ações (limpar, salvar), lista de linhas de 48 no
desktop e 64 no mobile. Cada item tem capa 40/48, título, artista, duração e
ações.

Desktop: painel de 360. Mobile: sheet.

## Tamanhos

| Medida | Desktop | Mobile |
| --- | --- | --- |
| largura | 360 | tela |
| linha | 48 | 64 |
| cabeçalho | 56 | 56 |
| capa | 40 | 48 |

## Tokens

`size.queuePanel`, `size.trackRow`, `size.listRowMobile`, `color.accent`,
`color.overlaySelected`, `color.overlayHover`, `elevation.1`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | lista na ordem |
| current | `accent` e barra de 2 px à esquerda |
| hover | ações visíveis |
| dragging | item elevado com `elevation.2` |
| vazia | estado vazio com ação "Adicionar à fila" |
| carregando | skeletons de linha |

## Comportamento

- Reordenar por arraste; a ordem é confirmada pelo engine.
- "Tocar agora" move o item e inicia.
- Remover não interrompe a faixa atual, salvo se for a própria.
- Limpar pede confirmação em dialog.

## Acessibilidade

- Lista com posição anunciada: "3 de 12".
- Reordenar por teclado: Alt+setas.
- Ações nomeadas; item atual marcado por texto, não só cor.
