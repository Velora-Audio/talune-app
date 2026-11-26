# Campo de busca

## Anatomia

Ícone de lupa de 20 à esquerda, campo sem borda visível em repouso, botão de
limpar à direita quando houver texto. Fundo `surfaceRaised`, raio `md`.

## Tamanhos

| Medida | Desktop | Mobile |
| --- | --- | --- |
| altura | 36 | 48 |
| largura máxima | 460 | tela menos 32 |
| padding horizontal | 12 | 16 |
| ícone | 16 | 20 |

## Tokens

`color.surfaceRaised`, `color.textPrimary`, `color.textMuted`,
`color.overlayHover`, `color.focus`, `radius.md`, `type.styles.body`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | placeholder `textMuted` |
| hover | `overlayHover` |
| focus | borda de 1 px `focus` e anel de 2 |
| preenchido | texto `textPrimary` e botão limpar |
| carregando | spinner de 16 à direita |
| erro | borda `danger`, mensagem abaixo |

## Comportamento

- Busca dispara após 250 ms de pausa, nunca a cada tecla.
- Enter confirma; Esc limpa e devolve foco.
- Sugestões aparecem em lista abaixo, com limite de 8.
- A busca não bloqueia a tela; resultados antigos ficam visíveis até os novos
  chegarem.

## Acessibilidade

- Nome acessível "Buscar".
- Resultados anunciados em contagem, não a lista inteira.
- Teclado: setas navegam sugestões; Enter escolhe.
