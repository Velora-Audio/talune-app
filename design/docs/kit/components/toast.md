# Toast

## Anatomia

Faixa curta com ícone opcional, mensagem `bodySmall` e ação única. Fundo
`surfaceRaised`, borda `border`, raio `md`, elevação 2.

## Tamanhos

| Medida | Desktop | Mobile |
| --- | --- | --- |
| largura máxima | 420 | tela menos 32 |
| altura mínima | 44 | 52 |
| posição | inferior central, 24 acima da player bar | acima do mini player |
| duração | 4 s | 4 s |

## Tokens

`color.surfaceRaised`, `color.textPrimary`, `color.textSecondary`,
`color.accent`, `color.danger`, `elevation.2`, `z.toast`,
`motion.fast`.

## Estados

| Estado | Comportamento |
| --- | --- |
| informativo | ícone neutro |
| sucesso | texto confirma sem ciano |
| erro | ícone `danger`, sem código técnico |
| ação | botão "Desfazer" quando aplicável |
| empilhado | no máximo 3; os antigos saem |

## Comportamento

- Não recebe foco e não bloqueia interação.
- Pausa o tempo com o ponteiro sobre ele.
- Erro com ação de repetir vira toast com botão, não dialog.

## Acessibilidade

- Anunciado como status, não como alerta, salvo erro.
- Nunca é o único lugar onde a informação existe.
