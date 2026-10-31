# Tokens

Arquivo canônico: [`tokens/talune.tokens.json`](../tokens/talune.tokens.json).

Versão 2. Grupos v1 continuam válidos; o kit adiciona sem remover.

## Grupos

| Grupo | Conteúdo |
| --- | --- |
| `meta` | nome, versão e data |
| `color` | base, texto, acento, qualidade, overlay, scrim |
| `type` | famílias, pesos, tamanhos legados e `styles` nomeados |
| `space` | escala de 0 a 64, mais `page` e `gap` |
| `radius` | 0, 4, 8, 12, 16 e pill |
| `motion` | durações, cover, tint, backdrop e easings |
| `elevation` | sombras 0 a 3 |
| `breakpoints` | compact, medium, expanded, wide |
| `size` | medidas de layout e alvo |
| `z` | camadas de empilhamento |
| `opacity` | estados de opacidade |

## Estilos de texto

`type.styles` substitui o uso direto de `sizeBody` e companhia. Cada estilo
tem `size`, `lineHeight`, `weight`, `tracking` e os pares `mobileSize` e
`mobileLineHeight`. Ver [tipografia do kit](kit/typography.md).

## Plataformas

`tokens/platform/{windows,macos,android,ios}.json` traz só o que muda:
família, altura de controle, anel de foco, mínimo de janela/tela e tab bar.
Cor, escala, raio e movimento não têm override.

## Regras

- Unidade de espaço e raio em pixels lógicos.
- Duração em milissegundos.
- Cor em hexadecimal RGB; alfa como oitavo par.
- Nome em camelCase e semântico.
- Token novo é aditivo; remoção exige migração nos apps.
- Valor fora da escala não entra sem passar por `docs/kit/decisions.md`.

## Geração

| Plataforma | Destino |
| --- | --- |
| Windows | `Design/Tokens.xaml` |
| Apple | `TaluneDesign/Tokens.swift` |
| Android | `design/Tokens.kt` |
| Galeria | `docs/kit/preview/index.html` |

O gerador da galeria está em `generators/preview/build.py` e roda com Python
sem dependências:

```bash
python generators/preview/build.py
python generators/preview/build.py --check
python -m unittest generators/preview/test_tokens.py -v
```
