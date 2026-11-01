# Cabeçalho de entidade

Padrão compartilhado dos heros de álbum, playlist, mix, rádio, artista e
perfil. Casos próprios vivem em `collection-header.md` e
`artist-header.md`; este arquivo fixa o que é comum.

## Anatomia

Capa à esquerda, bloco de dados à direita: tipo, título, byline com
avatar do dono, meta em maiúsculas e selo de qualidade. Abaixo, controles
de Play e Shuffle seguidos de botões legendados (adicionar, créditos,
share, mais) e, onde houver, filtro de faixas e tabela.

## Tamanhos

| Medida | Valor |
| --- | --- |
| capa | 240 |
| vão acima do header | 13 |
| vão hero–controles | 48 |
| vão controles–tabela | 48 |
| cabeçalho de tabela | 36 |
| pill de ação | 160 (114 estreita, mínimo 96) |

## Tokens

`size.collectionHero`, `type.sizeTitle` 32 encolhendo até 18,
`color.textPrimary`, `color.textSecondary`, `color.accent`,
`space.xl`, `motion.base`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | hero completo com ações |
| hover | play na capa quando aplicável |
| focus | anel de foco em capa e controles |
| loading | skeleton de hero com preview conhecido |
| erro | linha de erro com retry da página |
| indisponível | aviso de região, assinatura ou download bloqueado |

## Comportamento

- Título encolhe de 32 até 18; página estreita empilha capa e dados.
- Página estreita mantém só o primeiro controle mais o menu "Mais".
- Tabela preserva ordem do servidor; volumes ganham cabeçalho próprio.
- Rota de créditos do álbum acessível pelo botão de créditos. `WIP`:
  campos de créditos além de papéis e nomes.

## Acessibilidade

- Título como cabeçalho de página; meta como texto complementar.
- Capa com texto alternativo do nome da entidade.
- Todos os controles com nome acessível; ordem de foco antes da tabela.
