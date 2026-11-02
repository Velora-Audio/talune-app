# Fundamentos

## 1. Cor

### Superfícies

| Token | Valor | Uso |
| --- | --- | --- |
| `background` | `#000000` | janela e página |
| `surface` | `#18181B` | cartão e painel |
| `surfaceRaised` | `#242429` | hover, seleção, controle |
| `surfaceOverlay` | `#303036` | modal, menu, campo |

Elevação não muda a cor da superfície. Use `elevation` e `border` para separar
planos.

### Texto

| Token | Sobre `background` | Sobre `surface` | Uso |
| --- | --- | --- | --- |
| `textPrimary` | 21,0:1 | 17,7:1 | título e corpo |
| `textSecondary` | 9,6:1 | 8,1:1 | metadado |
| `textMuted` | 4,8:1 | 4,1:1 | só sobre `background` |

`textMuted` reprova 4.5:1 sobre `surface`, `surfaceRaised` e `surfaceOverlay`.
Sobre essas superfícies, use `textSecondary`. `disabledText` segue a mesma
regra e só aparece com opacidade `disabled`.

### Acento

`accent` `#33FFEE` marca reprodução, Lossless, progresso e foco. Ocupa menos de
5% da tela. Play, seleção e foco de teclado usam branco; o ciano é estado, não
decoração.

| Token | Uso |
| --- | --- |
| `accent` | tocando, progresso, foco, Lossless |
| `accentBright` | hover do acento |
| `accentPressed` | acento pressionado |
| `danger` | erro; sobre `surfaceOverlay` exige texto grande ou ícone |

### Qualidade

| Token | Valor | Tier |
| --- | --- | --- |
| `qualityLossless` | `#33FFEE` | Lossless e HiFi |
| `qualityHiRes` | `#FFD432` | Hi-Res, mesma cor de MAX |
| `qualityMaster` | `#FFD432` | MAX |
| `qualityLow` | `#E4E4E7` | abaixo de lossless |

MAX é o único dourado; Hi-Res exibe a mesma cor porque é o mesmo tier. O badge
usa fundo a 10% e texto ou borda na cor sólida. Valores medidos no app oficial
em `labs/UI-Official/screens/now-playing.md`, seção **Qualidade exibida**. Não
use o tier como única informação; sempre acompanhe o texto.

### Overlays e scrim

| Token | Valor | Uso |
| --- | --- | --- |
| `overlayHover` | `#FFFFFF0F` | hover sobre superfície |
| `overlayPressed` | `#FFFFFF1F` | pressed |
| `overlaySelected` | `#FFFFFF26` | item selecionado |
| `scrim` | `#000000B3` | atrás de sheet, modal e dialog |

### Bordas e foco

`border` `#FFFFFF14` é divisor de 1 px. Foco usa `focus` com espessura de
`size.focusRing` (3 desktop, 2 Windows e Android). O anel nunca é a única
indicação de estado.

## 2. Espaço

Escala: `none 0`, `xxs 2`, `xs 4`, `sm 8`, `md 12`, `lg 16`, `xl 24`,
`xxl 32`, `xxxl 48`, `4xl 64`. `page` 20 é padding de página; `gap` 40 separa
módulos.

- Espaço interno de componente: `sm` a `lg`.
- Separação entre grupos: `xl`.
- Separação entre seções: `gap`.
- Nunca use valor fora da escala, salvo medida de layout declarada.

## 3. Raio

`none 0`, `art 4`, `sm 4`, `md 8`, `lg 12`, `xl 16`, `pill 999`.

- Arte de capa: `art`.
- Botão e campo: `md`.
- Cartão: `lg`.
- Sheet e dialog: `xl`.
- Avatar e pill: `pill`.

## 4. Elevação

| Token | Uso |
| --- | --- |
| `0` | conteúdo plano |
| `1` | barra e cartão apoiado |
| `2` | menu e popover |
| `3` | dialog |

Sombra não substitui borda; use as duas quando o plano precisar de separação
em fundo preto.

## 5. Opacidade

`disabled 0.4`, `muted 0.6`, `scrim 0.7`, `hover 0.06`, `pressed 0.12`.

Opacidade de hover e pressed vale para overlay, não para o conteúdo inteiro.

## 6. Z-index

`content 0`, `sticky 10`, `overlay 100`, `sheet 200`, `dialog 300`,
`toast 400`.

Toast fica acima de dialog. Sheet cobre a player bar; dialog cobre o sheet.

## 7. Densidade

Desktop usa densidade confortável. Mobile usa alvo mínimo de 44 pt (iOS) ou
48 dp (Android). Nenhum controle clicável fica abaixo de 32 px no desktop e
44 px no mobile.

## 8. Regras

- Um valor, um token. Se falta token, a decisão entra em `decisions.md`.
- Cor nunca é o único indicador.
- Contraste mínimo 4.5:1 para texto normal e 3:1 para texto grande, ícone e
  foco.
- Não use gradiente como fundo de página; gradiente só deriva de capa.
