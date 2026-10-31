# Card de álbum

## Anatomia

Capa quadrada, título em `subheading` truncado em duas linhas, artista em
`bodySmall` e `textSecondary`. Sem card de fundo por padrão; a grade usa só
espaço.

## Tamanhos

| Medida | Desktop | Mobile |
| --- | --- | --- |
| largura do card | 175 a 200 | 152 |
| capa | igual à largura | igual à largura |
| raio da capa | 4 | 4 |
| espaço capa/texto | 8 | 8 |
| colunas | 5 a 8 por fileira | 2 por fileira |

## Tokens

`radius.art`, `color.textPrimary`, `color.textSecondary`, `space.sm`,
`space.md`, `motion.fast`, `color.accent`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | capa e texto |
| hover | capa com levemente mais brilho e botão de play sobreposto |
| pressed | escala 0.98 |
| focus | anel na capa |
| playing | título em `accent` e indicador sobre a capa |
| loading | skeleton de mesmo tamanho |

## Comportamento

- Clique abre o álbum; o botão de play sobre a capa toca sem abrir.
- Botão de play sobre a capa só aparece em hover no desktop; em mobile fica
  sempre visível.
- Título em duas linhas no máximo.

## Acessibilidade

- Nome acessível: álbum e artista.
- Botão de play tem nome próprio.
- Foco na capa, não no texto separado.
