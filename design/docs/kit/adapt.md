# Adaptação por plataforma

Duas famílias de layout, uma linguagem visual.

| Faixa | Largura | Layout |
| --- | --- | --- |
| compact | até 599 | mobile |
| medium | 600 a 1023 | mobile largo ou desktop estreito |
| expanded | 1024 a 1439 | desktop |
| wide | 1440 ou mais | desktop com fila fixa |

O cliente escolhe layout pela largura da viewport, não pelo sistema. Janela de
desktop estreita usa o layout mobile? Não: abaixo de 960 a janela para de
encolher. O layout mobile roda em Android e iOS; Android TV usa o layout de
10 pés, com D-pad e foco ampliado.

## Overrides

| Item | Windows | macOS | Android | iOS |
| --- | --- | --- | --- | --- |
| Família | Geist | Geist | Geist | Geist |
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

| Entrada | Desktop | Mobile | TV |
| --- | --- | --- | --- |
| Ponteiro | hover e pressed | toque sem hover | não |
| Teclado | foco visível, atalhos | teclado externo opcional | não |
| D-pad | não é alvo do kit | controle opcional | foco visível e navegação completa |

`hover` não existe em toque. Em mobile, `overlayHover` nunca aparece; use
`overlayPressed`. Em TV, o foco é o estado principal e nunca some.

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

O cliente consome os tokens como CSS custom properties:

| Token | CSS |
| --- | --- |
| cor hex | `--tl-color-*` com hex RGB e alfa como oitavo par |
| tamanho px | `px` lógicos |
| tracking em | `letter-spacing` em `em` |
| easing | `cubic-bezier` |
| duração ms | `ms` |

Tracking `0.12` em corpo 12 equivale a 1,44 px. O CSS usa o valor fracionário;
não arredonde antes da composição.

Cores de 8 dígitos seguem a ordem do token: RGB + alfa. Não reordene para
ARGB sem converter.
