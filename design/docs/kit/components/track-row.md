# Linha de faixa

## Anatomia

Na ordem: número ou indicador de reprodução (24), capa 40 (opcional fora de
álbum), título em `body`, artista em `bodySmall` e `textSecondary`, duração em
`numeric`, ações de linha.

Desktop usa tabela sem card por linha. Mobile usa linha alta com capa.

## Tamanhos

| Medida | Desktop | Mobile |
| --- | --- | --- |
| altura | 48 | 64 |
| capa | 40 | 48 |
| padding horizontal | 8 | 16 |
| espaçamento entre colunas | 12 | 12 |

## Tokens

`color.textPrimary`, `color.textSecondary`, `color.accent`,
`color.overlayHover`, `color.overlaySelected`, `space.sm`, `space.md`,
`size.trackRow`, `size.listRowMobile`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | fundo transparente |
| hover | `overlayHover` e ações visíveis |
| selected | `overlaySelected`, título em `textPrimary` |
| playing | título em `accent` e ícone de equalizador |
| focus | anel de foco na linha |
| disabled | opacidade `disabled`, sem ação |
| indisponível | `textMuted` e motivo em tooltip |

## Comportamento

- Clique toca a faixa; duplo clique no desktop enfileira.
- Ações aparecem no hover; em mobile ficam sempre visíveis no menu.
- Arraste reordena quando a lista for a fila.
- Não use card por linha.

## Acessibilidade

- Nome acessível: número, título, artista e duração.
- Indicador de reprodução não depende só de cor.
- Ações de linha têm nome; menu acessível por teclado.
