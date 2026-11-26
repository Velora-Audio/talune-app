# Linha de configuração

## Anatomia

Rótulo `body` e descrição `bodySmall` à esquerda; controle à direita. Tipos:
alternância, seleção, valor, ação e navegação.

## Tamanhos

| Medida | Desktop | Mobile |
| --- | --- | --- |
| altura mínima | 56 | 64 |
| padding horizontal | 16 | 16 |
| controle à direita | 32 de altura | 44 |
| separador | 1 px `border` | 1 px |

## Tokens

`color.textPrimary`, `color.textSecondary`, `color.accent`,
`color.surfaceRaised`, `color.border`, `color.danger`,
`type.styles.body`, `type.styles.bodySmall`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | rótulo e controle |
| hover | `overlayHover` |
| focus | anel no controle |
| disabled | opacidade `disabled` |
| alterado | valor novo sem toast; confirmação só em ação destrutiva |
| erro | descrição em `danger` |

## Comportamento

- Alternância aplica na hora.
- Seleção abre menu ou sheet.
- Ação destrutiva pede confirmação.
- Navegação empilha tela e mostra seta à direita.

## Acessibilidade

- Rótulo associado ao controle.
- Descrição é ajuda, não nome.
- Estado de alternância é anunciado.
- Nenhuma linha depende de cor para indicar valor.
