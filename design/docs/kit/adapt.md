# Adaptação por plataforma

Duas famílias de layout, uma linguagem visual.

| Faixa | Largura | Layout |
| --- | --- | --- |
| compact | até 599 | mobile |
| medium | 600 a 1023 | mobile largo ou desktop estreito |
| expanded | 1024 a 1439 | desktop |
| wide | 1440 ou mais | desktop com fila fixa |

O app escolhe layout pela largura da janela, não pelo sistema. Janela de
desktop estreita usa o layout mobile? Não: abaixo de 960 a janela para de
encolher. O layout mobile só roda em Android e iOS.

## Overrides

| Item | Windows | macOS | Android | iOS |
| --- | --- | --- | --- | --- |
| Família | Segoe UI Variable | SF Pro | Roboto | SF Pro |
| Altura de controle | 32 | 28 | 48 | 44 |
| Anel de foco | 2 | 3 | 2 | 3 |
| Largura mínima | 960 | 960 | 360 | 375 |
| Altura mínima | 640 | 640 | 640 | 667 |
| Tab bar | não | não | 56 | 49 |

Nada além disso muda entre plataformas.

## O que nunca muda

- Paleta, acento e cores de qualidade.
- Escala tipográfica e estilos nomeados.
- Escala de espaço, raio, elevação e z-index.
- Movimento: durações e easings do token.
- Estados e foco visível.

## Desktop

- Rail fixo de 240; colapsa para 72 abaixo de 1024.
- Fila fixa de 360 a partir de 1440; abaixo disso é overlay.
- Player bar de 88 sempre visível.
- Alvos de mouse podem ser menores que no mobile, nunca abaixo de 32.

## Mobile

- Header de 56, tab bar no rodapé, mini player de 64 acima da tab bar.
- Player completo é sheet de altura total, não tela empilhada.
- Fila é sheet lateral ou inferior, conforme largura.
- Safe area de topo e base sempre respeitada.
- Alvo mínimo de 44 pt (iOS) e 48 dp (Android).

## Entrada

| Entrada | Desktop | Mobile |
| --- | --- | --- |
| Ponteiro | hover e pressed | toque sem hover |
| Teclado | foco visível, atalhos | teclado externo opcional |
| D-pad | não é alvo do kit | só em TV, fora deste kit |

`hover` não existe em toque. Em mobile, `overlayHover` nunca aparece; use
`overlayPressed`.

## Movimento

Em mobile, `cover` e `backdrop` continuam, mas o zoom de fundo não entra.
Reduced motion remove zoom, parallax e crossfade de capa; troca de estado
passa a ser instantânea.

## Orientação

- Desktop: livre, mínimo 960×640.
- Mobile retrato: padrão.
- Mobile paisagem: lista vira duas colunas; player completo mantém capa à
  esquerda e controles à direita.

## Conversão de token

| Token | Windows | macOS e iOS | Android |
| --- | --- | --- | --- |
| cor hex | `Color` em XAML | `UIColor`/`Color` | `Color(0xAARRGGBB)` |
| tamanho px | `x:Double` | `CGFloat` | `dp` |
| tracking em | `FontStretch`/`CharacterSpacing` | `kern` = em × tamanho | `letterSpacing` em sp |
| easing | `KeySpline` | `CAMediaTimingFunction` | `CubicBezierEasing` |
| duração ms | `Duration` | `TimeInterval` em segundos | `tween` em ms |

Tracking `0.12` em corpo 12 equivale a 1,44 px. Arredonde para o inteiro mais
próximo na plataforma que só aceita pixel.

Cores de 8 dígitos seguem a ordem do token: RGB + alfa. Não reordene para
ARGB sem converter.
