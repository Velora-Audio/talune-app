# Abas

## Anatomia

Fileira de rótulos `label`, com indicador de 2 px sob o ativo. Usada em
Now Playing (Letra, Créditos, Fila) e em biblioteca.

## Tamanhos

| Contexto | Altura | Espaço entre abas | Padding |
| --- | --- | --- | --- |
| desktop | 40 | 24 | 4 |
| mobile | 44 | 16 | 4 |

## Tokens

`color.textSecondary`, `color.textPrimary`, `color.accent`,
`color.overlayHover`, `type.styles.label`, `size.focusRing`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | `textSecondary` |
| hover | `overlayHover` |
| selected | `textPrimary` e indicador `accent` |
| focus | anel |
| disabled | `textMuted` |
| overflow | rolagem horizontal sem barra |

## Comportamento

- Uma aba por vez; conteúdo troca sem recarregar a tela.
- Em mobile, no máximo quatro abas visíveis; o resto rola.
- Não use aba como navegação principal; para isso existe rail e tab bar.

## Acessibilidade

- Papel de tablist, tab e tabpanel.
- Setas movem entre abas; Home e End vão às pontas.
- Aba selecionada é anunciada.
