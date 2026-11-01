# Context menu

Menu de contexto de faixa, álbum, artista e playlist.

## Anatomia

Cabeçalho opcional com capa e nome do item; lista de ações com ícone
e rótulo; submenu em cascata para playlist e compartilhamento.

## Medidas

Largura `size.contextMenu` 280. Item de 40 px com ícone 24 e rótulo 14.
Submenu abre ao lado com atraso de 100 ms no hover; fecha 100 ms após
sair. Cartão com raio 8 e sombra de diálogo.

## Tokens

`size.contextMenu`, `color.surfaceOverlay` no fundo, `type.sizeBody`
14 no rótulo, `motion.fast` 150 ms na abertura.

## Estados

- Aberto, hover, foco, disabled com motivo (ex.: download bloqueado).
- Submenu com indicador de expansão.
- Destrutivo (bloquear, excluir, remover) em `danger`.

## Comportamento

Fecha com Escape, clique no backdrop e perda de foco. Ações por tipo:

| Tipo | Ações |
| --- | --- |
| Faixa | tocar agora, tocar a seguir, adicionar à fila, adicionar à playlist, ir ao álbum, ir ao artista, rádio da faixa, compartilhar, copiar link, bloquear faixa |
| Álbum | tocar, embaralhar, adicionar à coleção, baixar, adicionar à playlist, ir ao artista, compartilhar, copiar link |
| Artista | tocar top tracks, rádio do artista, seguir, bloquear artista, compartilhar, copiar link |
| Playlist | tocar, embaralhar, editar, mover para pasta, compartilhar, copiar link, excluir |

Ordem fixa por tipo; ação primária sempre primeiro. Quebra de seção
entre reprodução, coleção e compartilhamento.

## Acessibilidade

Papel de menu com setas, Enter ativa, Escape fecha e devolve o foco
ao ponto de origem. Itens desabilitados anunciam o motivo.
