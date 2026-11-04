# Linha de playlist

Linha da lista "Todas as playlists" na rail.

## Anatomia

Capa à esquerda, título e subtítulo empilhados, comando de play na capa
e menu de contexto por linha. Pastas agrupam playlists com nome, contagem
e estado colapsado; indentação marca profundidade.

## Tamanhos

| Medida | Valor |
| --- | --- |
| linha | 52 |
| capa | 40 |
| botões de criar e ordenar | 24 |
| cabeçalho "Todas as playlists" | 54 |

## Tokens

`size.trackRow`, `color.textPrimary`, `color.textSecondary`,
`color.overlayHover`, `color.overlaySelected`, `color.accent`,
`radius.art`, `motion.fast`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | título `textPrimary`, subtítulo `textSecondary` |
| hover | fundo `overlayHover`, play visível sobre a capa |
| pressed | fundo `overlayPressed` |
| focus | anel de foco |
| playing | selo de volume sobre a capa, título `textPrimary` |
| disabled | opacidade `disabled` |

## Comportamento

- Play na capa toca ou pausa; retoma no lugar quando é a playlist atual.
- Arrastar solta em linha de pasta ou slot; ordem local por arrasto.
- Filtro de texto e ordenação aplicados antes de pins; menu de ordenação
  mostra só modos suportados. `WIP`: persistência de ordem no cliente.
- Criar oferece "Playlist" ou "Pasta".

## Acessibilidade

- Linha com nome da playlist e posição anunciados.
- Play e menu com nomes próprios, não só ícone.
- Estado de reprodução anunciado por texto, não só pelo selo.
