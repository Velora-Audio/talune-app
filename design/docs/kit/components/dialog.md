# Dialog

## Anatomia

Scrim, cartão centrado com título `heading`, corpo `body`, ações à direita
(secundária e primária). Largura de 480 no desktop, quase total no mobile.

## Tamanhos

| Medida | Desktop | Mobile |
| --- | --- | --- |
| largura | 480 | tela menos 32 |
| padding | 24 | 20 |
| raio | 12 | 16 |
| ações | 32 de altura | 48 |

## Tokens

`color.scrim`, `color.surfaceRaised`, `color.textPrimary`,
`color.textSecondary`, `elevation.3`, `radius.lg`, `radius.xl`,
`z.dialog`, `motion.base`.

## Estados

| Estado | Mudança |
| --- | --- |
| abrindo | fade e escala de 0.98 para 1 em `base` |
| aberto | foco preso no cartão |
| ação em curso | botão primário com spinner, resto desabilitado |
| erro | mensagem acima das ações em `danger` |
| fechando | fade em `fast` |

## Comportamento

- Esc e clique no scrim fecham, salvo confirmação destrutiva.
- Uma ação primária por dialog.
- Foco volta ao elemento que abriu ao fechar.
- Nunca use dialog para conteúdo longo; use sheet ou tela.

## Acessibilidade

- Papel de dialog com título associado.
- Foco preso e leitura do título ao abrir.
- Ação primária tem nome claro: "Remover", não "OK".
