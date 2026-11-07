# Fila

## Anatomia

Cabeçalho com título e ações (limpar, salvar), lista de linhas de 48 no
desktop e 64 no mobile. Cada item tem capa 40/48, título, artista, duração e
ações.

Desktop: painel de 350. Flutuante candidato: 334 de largura, 8 da
borda direita, raio 12, entre top bar e player bar, com título, salvar,
fechar e abas Fila e Recentes. Mobile: sheet.

## Tamanhos

| Medida | Desktop | Mobile |
| --- | --- | --- |
| largura | 350 (`size.queuePanel`; candidato 334 no flutuante) | tela |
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
| vazia | "As faixas na fila aparecem aqui." com ação de adicionar |
| embaralhada | ordem do engine com selo de shuffle |
| carregando | skeletons de linha |

## Comportamento

- Reordenar por arraste; a ordem é confirmada pelo engine. Reordenação
  global exige fila local; sem engine ao vivo, só a fila local reordena.
- Abas Fila e Recentes; seção de contexto separada da seção do usuário.
- "Tocar agora" move o item e inicia.
- Remover não interrompe a faixa atual, salvo se for a própria.
- Limpar pede confirmação em dialog; salvar como playlist antes de limpar
  é oferecido no painel. Atalho `Q` abre e fecha.

## Acessibilidade

- Lista com posição anunciada: "3 de 12".
- Reordenar por teclado: Alt+setas.
- Ações nomeadas; item atual marcado por texto, não só cor.
