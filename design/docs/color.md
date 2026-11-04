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

| Token | Valor | Tier |
| --- | --- | --- |
| `qualityLossless` | `#33FFEE` | Lossless e HiFi |
| `qualityHiRes` | `#FFD432` | Hi-Res, mesma cor de MAX |
| `qualityMaster` | `#FFD432` | MAX |
| `qualityLow` | `#E4E4E7` | Low e lossy |

Par de uso do badge: fundo na cor do tier a 10% e texto ou borda na cor
sólida. No token a alfa é o oitavo par, então o fundo de MAX é
`#FFD4321A`. O JSON não tem estrutura de par; quem monta o badge aplica a
opacidade.

O cliente único usa os mesmos tokens em todos os alvos.

## Regras

- Ciano não é decoração; marca estado e qualidade.
- Ciano ocupa menos de 5% da tela.
- Texto sobre fundo preto usa branco ou cinza claro.
- Nunca usar cor como único indicador.
- Contraste mínimo 4.5:1 para texto.
- `textMuted` só sobre `background`; sobre superfície usar `textSecondary`.
- `qualityMaster` é o único dourado; `qualityHiRes` usa a mesma cor, porque
  Hi-Res e MAX são o mesmo tier exibido. Ver
  [decisões do kit](kit/decisions.md).
- `qualityLow` é branco; `textMuted` continua cinza e não serve de cor de
  qualidade.
