# Badge de qualidade

## Anatomia

Pill com label `badge`, fundo de 10% da cor do tier, borda de 1 px em 50% da
cor do tier. Formato do exemplo: `24/96 FLAC`, `16/44 FLAC`, `MAX`, `LOSSLESS`.

## Tamanhos

| Contexto | Altura | Padding | Raio |
| --- | --- | --- | --- |
| player bar | 22 | 8 | pill |
| linha de faixa | 18 | 6 | pill |
| now playing | 26 | 10 | pill |

## Tokens

`color.qualityLossless`, `color.qualityHiRes`, `color.qualityMaster`,
`color.qualityLow`, `radius.pill`, `type.styles.badge`.

## Bit-perfect

Badge separado, com texto `BIT-PERFECT`, fundo `accent` a 10% e texto
`accent`. Só aparece quando modo exclusivo, formato negociado igual ao
decodificado e volume em 100%. Caso contrário, mostra `COMPARTILHADO`,
`CONVERTIDO` ou `PRONTO` com `textSecondary`.

## Estados

| Estado | Comportamento |
| --- | --- |
| static | só informação |
| unknown | `qualityLow` e texto `—` |
| tooltip | detalha taxa, bits, codec e dispositivo |

## Regras

- Nunca use cor como única indicação; o texto sempre acompanha.
- `MAX` é o único tier dourado.
- Hi-Res segue em revisão: âmbar no token, ciano no app oficial.
- Não invente tier; valor desconhecido cai em `qualityLow`.

## Acessibilidade

- Texto pequeno não pode ser o único caminho; tooltip acessível.
- Contraste mínimo 4.5:1 para o texto do badge.
