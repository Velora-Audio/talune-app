# Mini player

## Anatomia

Só em mobile. Linha de 64: capa 48, título `bodySmall`, artista `caption`,
play/pause e próximo. Progresso de 2 px na base.

## Tamanhos

| Medida | Mobile |
| --- | --- |
| altura | 64 |
| capa | 48 |
| padding | 12 esquerda e direita |
| ícones | 24 |

## Tokens

`size.miniPlayer`, `size.coverRow`, `color.surfaceRaised`, `color.accent`,
`color.textPrimary`, `color.textSecondary`, `radius.md`, `elevation.1`.

## Estados

| Estado | Mudança |
| --- | --- |
| oculto | sem faixa carregada |
| default | faixa atual |
| buffering | spinner de 20 no lugar do play |
| pressed | `overlayPressed` |
| focus | anel |
| offline | mantém capa e título; play desabilitado |

## Comportamento

- Toque no corpo abre o player completo.
- Toque em play/pause não abre o player.
- Arraste para cima abre o player completo.
- Permanece acima da tab bar e respeita safe area.

## Acessibilidade

- Nome acessível com título e artista.
- Botões com nome próprio.
- Altura nunca menor que 56.
