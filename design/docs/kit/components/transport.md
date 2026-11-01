# Transporte

## Anatomia

Botões: anterior (32), play/pause (40 a 48), próximo (32). Embaralhar e
repetir ficam nas pontas, menores e em `textSecondary` quando inativos.

Play usa ícone preenchido branco sobre `surfaceRaised`; não usa ciano.

## Tamanhos

| Medida | Desktop | Mobile |
| --- | --- | --- |
| play | 40 | 56 |
| anterior/próximo | 32 | 48 |
| embaralhar/repetir | 28 | 44 |
| espaçamento | 8 | 12 |

## Tokens

`color.textPrimary`, `color.textSecondary`, `color.accent`,
`color.surfaceRaised`, `color.overlayHover`, `radius.pill`,
`size.focusRing`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | conforme função |
| hover | `overlayHover` |
| pressed | escala 0.95 |
| focus | anel |
| disabled | opacidade `disabled` sem faixa |
| ativo (shuffle/repeat) | `accent` e ponto de 4 px abaixo |
| buffering | play vira spinner de 20 |

## Comportamento

- Play alterna para pause; o estado vem do engine.
- Repetir cicla desligado, fila, faixa.
- Embaralhar não reordena a lista visível sem confirmação do engine.
- Teclas de mídia do sistema refletem o mesmo estado.

## Acessibilidade

- Nome por ação: Reproduzir, Pausar, Faixa anterior, Próxima faixa.
- Estado de reprodução é anunciado.
- Nenhum botão depende só do ícone para o leitor de tela.
