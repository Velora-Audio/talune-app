# Rail de navegação

## Anatomia

Marca no topo, lista de destinos, rodapé com configurações e perfil. Largura
240 expandido, 72 colapsado.

## Tamanhos

| Medida | Expandido | Colapsado |
| --- | --- | --- |
| largura | 240 | 72 |
| item | 40 | 40 |
| ícone | 20 | 24 |
| padding | 12 | 8 |
| marca | 32 | 32 |

## Tokens

`size.rail`, `size.railCollapsed`, `color.surface`, `color.overlaySelected`,
`color.accent`, `color.textPrimary`, `color.textSecondary`,
`color.overlayHover`, `radius.md`, `motion.fast`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | texto e ícone `textSecondary` |
| hover | `overlayHover` |
| active | fundo `overlaySelected`, barra de 2 px `accent`, texto `textPrimary` |
| focus | anel |
| collapsed | só ícone, tooltip no hover e no foco |

## Comportamento

- Colapso automático abaixo de 1024; manual persiste.
- Item ativo nunca usa ciano como fundo.
- Clique troca conteúdo sem recarregar a janela.
- Estado de conexão no rodapé não usa ciano.

## Acessibilidade

- Lista de navegação com item atual anunciado.
- Tooltip acessível no modo colapsado.
- Ordem de foco de cima para baixo.
