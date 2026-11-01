# Collection header

Cabeçalho de álbum e playlist. Cobre também mix: usa o mesmo layout
com selo de mix.

## Anatomia

Capa à esquerda; eyebrow de tipo; título; artista ou dono; metadados
(ano, faixas, duração); badge de qualidade; ações play, shuffle,
download, favoritar e menu.

## Medidas

Altura total `size.collectionHero` 480. Capa 200–240 no desktop
(136 em layout estreito). Bloco de ação com 112 de altura. Título em
`sizeDisplay` 32–48; meta em 60% branco.

## Tokens

`size.collectionHero`, `radius.art` 4 na capa, `type.sizeTitle` 32,
`color.textSecondary` nos metadados, `motion.tint` 450 ms no fundo
derivado da capa.

## Estados

- Álbum: capa, artista, ano, selo de qualidade por tier.
- Playlist: dono, contagem, data de modificação, selo de pasta.
- Vazia: texto explicativo com ação de adicionar faixa.
- Indisponível por região ou assinatura: linha em `textMuted` sem play.
- Download bloqueado: ação desabilitada com motivo em tooltip.
- Não encontrada: erro com voltar para a biblioteca.

## Comportamento

Fundo full-bleed derivado da capa com gradiente para preto. Um play
sólido como ação primária; shuffle secundário. Faixas em tabela de
48 px sem card por linha. Créditos abrem rota própria do álbum.

## Acessibilidade

Título de nível 1 com tipo e artista vinculados. Play e shuffle com
rótulo; capa decorativa oculta de leitor de tela. Contraste de meta
mínimo 4.5:1 sobre o gradiente.
