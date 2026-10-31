# Componentes

Este arquivo é a visão de produto. A especificação operacional, com anatomia,
tamanhos e estados, está em [`../kit/components.md`](../kit/components.md).

## Núcleo

| Componente | Uso |
| --- | --- |
| Botão primário | ação principal |
| Botão secundário | ação neutra |
| Botão de ícone | play, pause, next, like |
| Capa | álbum, playlist, faixa |
| Badge de qualidade | LOSSLESS, HI-RES, MASTER |
| Linha de faixa | número, título, duração, menu |
| Cabeçalho de álbum | capa, título, artista, play |
| Barra de progresso | seek |
| Fila | lista ordenável |
| Mini player | persistente |
| Estado vazio | texto e ação |
| Estado de erro | mensagem e retry |

## Regras

- Componente não conhece fonte de dados.
- Componente recebe estado pronto.
- Ação é callback.
- Tema vem de tokens.
- TV recebe variante com foco ampliado.
- Toda variante tem estado hover, pressed, focus e disabled.
