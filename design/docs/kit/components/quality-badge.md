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

Fundo a 10% da cor do tier e texto ou borda na cor sólida. MAX `#FFD432`,
HiFi `#33FFEE`, Low `#E4E4E7`. O token não guarda o par; o componente aplica a
opacidade. Origem: `labs/UI-Official/screens/now-playing.md`, seção
**Qualidade exibida**.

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
- `MAX` é o único tier dourado; Hi-Res usa a mesma cor `#FFD432`.
- Não invente tier; valor desconhecido cai em `qualityLow`.

## Acessibilidade

- Texto pequeno não pode ser o único caminho; tooltip acessível.
- Contraste mínimo 4.5:1 para o texto do badge.
