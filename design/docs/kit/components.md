# Componentes

## Regras

- Componente recebe estado pronto; não busca dado.
- Ação é callback; componente não navega por conta própria.
- Cor, tamanho, raio e movimento vêm de token.
- Todo componente tem `default`, `hover`, `pressed`, `focus` e `disabled`.
- `selected` só existe quando o componente representa escolha.
- `loading` substitui conteúdo por skeleton com a mesma medida.
- Nome acessível em todo controle, inclusive ícone.
- Nada de hover em mobile; use pressed.
- Variante de TV fica fora deste kit.

## Anatomia mínima

Todo spec de componente descreve, nesta ordem: anatomia, tamanhos por
plataforma, tokens, estados, comportamento e acessibilidade.

## Índice

| Componente | Arquivo |
| --- | --- |
| Botão | `components/button.md` |
| Capa | `components/cover.md` |
| Linha de faixa | `components/track-row.md` |
| Card de álbum | `components/album-card.md` |
| Badge de qualidade | `components/quality-badge.md` |
| Progresso | `components/progress.md` |
| Transporte | `components/transport.md` |
| Fila | `components/queue.md` |
| Mini player | `components/mini-player.md` |
| Abas | `components/tabs.md` |
| Campo de busca | `components/search-field.md` |
| Linha de configuração | `components/settings-row.md` |
| Dialog | `components/dialog.md` |
| Toast | `components/toast.md` |
| Estado vazio e erro | `components/empty-state.md` |
| Rail de navegação | `components/rail.md` |
| Tab bar | `components/tab-bar.md` |
| Cabeçalho de artista | `components/artist-header.md` |
| Cabeçalho de coleção | `components/collection-header.md` |
| Resultados de busca | `components/search-results.md` |
| Menu de contexto | `components/context-menu.md` |
| Letras | `components/lyrics-panel.md` |
| Créditos | `components/credits-panel.md` |
| Equalizador | `components/equalizer.md` |
| Visualizador | `components/visualizer.md` |

## Tamanhos de referência

| Medida | Valor |
| --- | --- |
| Altura de controle desktop | 32 Windows, 28 macOS |
| Altura de controle mobile | 48 Android, 44 iOS |
| Linha de faixa desktop | 48 |
| Linha de lista mobile | 64 |
| Capa em linha | 40 |
| Capa no player | 52 |
| Raio de arte | 4 |
| Anel de foco | 3 desktop, 2 Windows e Android |
