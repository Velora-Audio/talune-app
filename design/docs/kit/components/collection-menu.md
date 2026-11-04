# Menu da coleção

Submenu da Coleção na rail: flyout ao lado da linha ou 9 linhas próprias
sob o cabeçalho.

## Anatomia

Linha da Coleção seguida de submenu com 9 itens: Mixes e rádio,
Playlists, Álbuns, Faixas, Vídeos, Perfis, Compras, Salvar para depois,
Baixados. Clique na linha abre Faixas por padrão.

## Tamanhos

| Medida | Valor |
| --- | --- |
| item do flyout | 190 por 40 |
| linha sob cabeçalho | `size.sidebarRow` 40 |

## Tokens

`size.sidebarRow`, `color.surfaceOverlay`, `color.overlayHover`,
`color.overlaySelected`, `color.textPrimary`, `color.textSecondary`,
`elevation.2`, `motion.fast`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | texto `textSecondary` |
| hover | fundo `overlayHover` |
| focus | anel de foco; abre o flyout por teclado |
| active | fundo `overlaySelected`, texto `textPrimary` |
| disabled | opacidade `disabled` |

## Comportamento

- Flyout abre ao lado da linha com hover ou foco; Esc fecha.
- Com a opção de mostrar a coleção na rail, o flyout vira 9 linhas
  próprias sob o cabeçalho "Coleção".
- Rota por item: mixes, playlists, albums, liked, videos, artists,
  purchases, save-for-later, downloaded.
- Itens sem backend no cliente (Compras, Salvar para depois, Baixados)
  levam a vazio honesto. `WIP`.

## Acessibilidade

- Submenu com papel de menu e item atual anunciado.
- Abrir, navegar e fechar tudo por teclado.
- Nomes localizados com destino anunciado.
