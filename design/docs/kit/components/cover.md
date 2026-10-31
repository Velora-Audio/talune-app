# Capa

## Anatomia

Imagem quadrada com raio `art`, recorte `cover`, sobre `surfaceRaised`.
Placeholder com glifo de nota em `textMuted`, centralizado. Borda de 1 px
`border` quando a capa estiver sobre fundo claro da própria arte.

## Tamanhos

| Uso | Desktop | Mobile |
| --- | --- | --- |
| linha de faixa | 40 | 48 |
| card de álbum | 160 a 200 | 152 |
| cabeçalho de álbum | 200 a 240 | 160 |
| player bar | 52 | 48 |
| now playing | 500 a 620 | até 70% da largura |

Raio `art` em todos os tamanhos. Capa de artista em mobile usa `pill` só no
avatar; arte de álbum nunca é circular.

## Tokens

`radius.art`, `color.surfaceRaised`, `color.textMuted`, `color.border`,
`elevation.0`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | arte |
| loading | bloco `surfaceRaised` sem glifo |
| sem arte | placeholder com glifo |
| hover | zoom de 1.02 em `motion.fast`, só desktop |
| focus | anel de foco quando a capa for acionável |

## Comportamento

- Transição entre capas: crossfade de `motion.cover`.
- Fundo derivado da capa usa lightness ~30% e nunca é branco.
- Não distorça a arte; preserve o quadrado.

## Acessibilidade

- Texto alternativo: álbum e artista.
- Capa acionável tem nome acessível, não só o glifo.
- Zoom de hover não é obrigatório para entender a tela.
