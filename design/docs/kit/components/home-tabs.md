# Abas da home

Abas do feed na Home: Para você, Seleções dos Editores, Uploads.

## Anatomia

Três abas em linha sobre as prateleiras; Uploads some quando a aba de
uploads está oculta.

## Tamanhos

| Medida | Valor |
| --- | --- |
| texto | 14 com altura 22, medium |
| vão entre abas | 16 |
| underline da ativa | 2 |

## Tokens

`type.sizeBody` 14, `type.weightMedium`, `color.textPrimary` na ativa,
`color.textSecondary` nas demais, `color.accent` no underline,
`motion.fast`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | texto `textSecondary` |
| hover | texto `textPrimary` |
| focus | anel de foco |
| active | texto `textPrimary` com underline `accent` de 2 px |
| disabled | opacidade `disabled` |

## Comportamento

- Troca o feed sem recarregar a página; cada feed tem estado próprio de
  carregamento, erro com retry e vazio.
- Seleções dos Editores e Uploads leem feeds próprios; cartões e grade
  compacta seguem o mesmo padrão do Para você.
- Sem dado real no cliente, abas de Editores e Uploads são `WIP` e não
  inventam conteúdo.

## Acessibilidade

- Papel de tab com aba selecionada anunciada.
- Navegação por setas entre abas.
- Conteúdo da aba anunciado na troca.
