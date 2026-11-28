# Tab bar

## Anatomia

Só em mobile. Até cinco destinos com ícone de 24 e label `label`. Indicador
de 2 px no ativo. Fundo `background` com borda superior `border`.

## Tamanhos

| Medida | Android | iOS |
| --- | --- | --- |
| altura | 56 | 49 + safe area |
| ícone | 24 | 24 |
| label | 11/16 | 11/16 |
| indicador | 2×16 | 2×16 |
| alvo mínimo | 48 | 44 |

## Tokens

`size.tabBar`, `color.background`, `color.border`, `color.accent`,
`color.textPrimary`, `color.textSecondary`, `color.overlayHover`,
`type.styles.label`, `z.sticky`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | `textSecondary` |
| active | `textPrimary` e indicador `accent` |
| pressed | `overlayPressed` |
| focus | anel |
| badge | contador em `accent` com fundo `background` |

## Comportamento

- Troca de aba preserva o estado de rolagem de cada aba.
- Tocar na aba ativa rola ao topo.
- Tab bar nunca some; só o mini player aparece acima dela.

## Acessibilidade

- Papel de tablist; aba atual anunciada.
- Label sempre visível, não só ícone.
- Alvo de toque nunca menor que 44.
