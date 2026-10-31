# Cor

Fonte canônica: [`tokens/talune.tokens.json`](../tokens/talune.tokens.json).

## Base

| Token | Valor | Uso |
| --- | --- | --- |
| `background` | `#000000` | fundo do app |
| `surface` | `#18181B` | cartão e painel |
| `surfaceRaised` | `#242429` | hover, seleção e botão |
| `surfaceOverlay` | `#303036` | modal, menu e campo |
| `textPrimary` | `#FFFFFF` | texto principal |
| `textSecondary` | `#AFAFB6` | metadado |
| `textMuted` | `#787887` | desabilitado |
| `border` | `#FFFFFF14` | divisor |
| `accent` | `#33FFEE` | tocando, Lossless, progresso e foco |
| `accentBright` | `#99FFF7` | hover do acento |
| `accentPressed` | `#3D8F88` | acento pressionado |
| `focus` | `#33FFEE` | foco de teclado/TV |
| `danger` | `#FF5A5F` | erro |

## Qualidade

| Token | Valor |
| --- | --- |
| `qualityLossless` | `#33FFEE` |
| `qualityHiRes` | `#F59E0B` |
| `qualityMaster` | `#FFD432` |
| `qualityLow` | `#787887` |

## Regras

- Ciano não é decoração; marca estado e qualidade.
- Ciano ocupa menos de 5% da tela.
- Texto sobre fundo preto usa branco ou cinza claro.
- Nunca usar cor como único indicador.
- Contraste mínimo 4.5:1 para texto.
- `textMuted` só sobre `background`; sobre superfície usar `textSecondary`.
- `qualityHiRes` está em revisão: o app oficial usa ciano. Ver
  [decisões do kit](kit/decisions.md).
