# Tipografia

Fonte canônica: [`tokens/talune.tokens.json`](../tokens/talune.tokens.json).

## Fonte

`Geist` para corpo, labels, UI e título. `Geist Mono` para números, tempo, bit
depth e taxa. As duas são OFL-1.1 e entram embutidas com o `OFL.txt`.

Nenhuma outra família entra como fallback.

## Escala

| Token | Tamanho | Uso |
| --- | --- | --- |
| `sizeDisplay` | 48 | capa e hero |
| `sizeTitle` | 32 | título de tela |
| `sizeHeading` | 24 | seção |
| `sizeBody` | 16 | texto |
| `sizeCaption` | 12 | metadado |

## Pesos

- 400 regular.
- 500 medium.
- 600 semibold.
- 700 bold.

## Estilos nomeados

`type.styles` define 11 estilos com tamanho, line height, peso, tracking e
tamanho mobile. É a referência para telas novas. Ver
[tipografia do kit](kit/typography.md).

## Regras

- Título curto e editorial.
- Metadado em caixa alta só com tracking `0.12em`.
- Não usar mais de três tamanhos por tela.
- Corpo usa 16/24; display usa 1.1. `lineHeightBody` 1.4 é legado.
