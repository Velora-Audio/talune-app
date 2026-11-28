# Credits panel

Painel de créditos da faixa e do álbum no now playing.

## Anatomia

Grupos por papel (intérpretes, compositores, produção, selo) com nome
e função; cabeçalho com link para os créditos do álbum.

## Medidas

Mesma largura do painel de letras, máximo `size.lyricsPanel` 560.
Nome 16 medium; papel 12 uppercase com tracking `0.12em`; gap 24
entre grupos.

## Tokens

`size.lyricsPanel`, `type.sizeBody`, `type.sizeMicro` 10 no papel,
`color.textSecondary` na função, `space.xl` 24 entre grupos.

## Estados

- Com créditos: grupos por papel com navegação para artista.
- Parcial: mostra grupos disponíveis com nota de incompleto.
- Vazio: texto explicativo com link para créditos do álbum.
- Erro: mensagem com retry.
- `WIP`: créditos de faixa no cliente ainda são placeholder; créditos do
  álbum usam abas de cartões por faixa mais Info.

## Comportamento

Nome de pessoa navegável abre o artista quando existir vínculo;
sem vínculo, abre busca pelo nome. Aba de créditos do now playing lista
papéis, pessoas, ano e linha de copyright. Rota própria de créditos do
álbum acessível pelo cabeçalho. Lista virtualizada em álbuns longos.

## Acessibilidade

Cada grupo é uma seção com título de papel; nomes são links com
destino anunciado. Foco visível de 3 px em todos os nomes.
