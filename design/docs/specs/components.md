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
| Linha de faixa | número, título, duração, menu ([kit](../kit/components/track-row.md)) |
| Cabeçalho de álbum | capa, título, artista, play ([kit](../kit/components/collection-header.md)) |
| Cabeçalho de artista | imagem, nome, seguidores, play ([kit](../kit/components/artist-header.md)) |
| Barra de progresso | seek |
| Fila | lista ordenável ([kit](../kit/components/queue.md)) |
| Letras | letra sincronizada ([kit](../kit/components/lyrics-panel.md)) |
| Créditos | créditos por papel ([kit](../kit/components/credits-panel.md)) |
| Menu de contexto | faixa, álbum, artista, playlist ([kit](../kit/components/context-menu.md)) |
| Equalizador | 10 bandas com espectro ([kit](../kit/components/equalizer.md)) |
| Visualizador | espectro e formas ([kit](../kit/components/visualizer.md)) |
| Busca | top result e seções ([kit](../kit/components/search-results.md)) |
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
