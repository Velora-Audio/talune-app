# Player bar

Barra fixa de reprodução na base da janela. Botões de transporte vivem
em `transport.md`; este arquivo fixa as três zonas e o seek.

## Anatomia

Esquerda (flexível): capa com menu, título, artista e favoritar. Centro:
transporte mais seek com tempos. Direita: letra, fila, saída, volume e
pill de qualidade na extrema direita.

## Tamanhos

| Medida | Valor |
| --- | --- |
| altura | `size.playerBar` 88 |
| capa | 52 |
| botões embaralhar/repetir | `size.playerAction` 32 |
| botões anterior/play/próximo | 40 |
| vão entre botões | 8 |
| seek | largura menos 112, clamp 120–704 |
| tempos | 12 |
| popup de volume | 32 por 98, faixa de 4 por 75 |

## Tokens

`size.playerBar`, `size.playerAction`, `type.sizeBody`,
`color.textPrimary`, `color.textSecondary`, `color.accent`,
`color.overlaySelected`, `motion.base`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | controles ativos com faixa atual |
| hover | realce em zona e botão |
| focus | anel de foco por controle |
| ativo | embaralhar, repetir e favoritar com disco `overlaySelected` |
| sem faixa | controles apagados, tempos `0:00`, sem pill |
| carregando | play vira spinner |
| travado | volume fixo em 100% com tooltip; bit-perfect visível |

## Comportamento

- Clique na área livre alterna o Now Playing; clique na capa ou no
  título abre o Now Playing.
- Seek mostra preview da posição arrastada e confirma ao soltar; volume
  local aplica contínuo, remoto só no release.
- Pill de qualidade abre Configurações de reprodução; some sem playback
  local.
- `WIP`: volume editável e mute no cliente.

## Acessibilidade

- Cada zona é um grupo com nome: agora tocando, transporte, saída.
- Tempos em texto, não só barra; seek operável por setas.
- Estado de reprodução anunciado; teclas de mídia refletem o mesmo.
