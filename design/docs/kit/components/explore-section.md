# Seção do Explore

Módulo do Explore: título, pills, grade de links, prateleiras de cartões
e tabela de faixas.

## Anatomia

Título da página seguido de linhas de pills, grade de links com ícone,
prateleiras de cartões com setas e "Ver tudo", e tabelas de faixas com 5
linhas antes do "Ver tudo". Promos viram cartões editoriais largos.

## Tamanhos

| Medida | Valor |
| --- | --- |
| título | 27 bold, vão 24 |
| pill | `size.exploreChip` 46, vão 20, raio 12 |
| linha de link | 58, grade de 3 colunas |
| tabela de módulo | 5 linhas |
| cartão de vídeo | 16:9, 4 ou mais por linha |

## Tokens

`size.exploreChip`, `type.sizeTitle`, `color.textPrimary`,
`color.textSecondary`, `color.surfaceRaised`, `radius.md`,
`motion.base`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | módulos na ordem do servidor |
| hover | cartão eleva play; pill realça |
| focus | anel de foco em pill, link e cartão |
| loading | skeletons de pills, prateleira e faixas |
| erro | linha de erro com retry da página |
| vazio | módulo vazio some, sem placeholder infinito |

## Comportamento

- "Ver tudo" abre página de dados (grade ou tabela) com "Carregar mais".
- Abertura de módulo guarda o título para o cabeçalho.
- Gêneros, humores e décadas vêm do servidor, sem lista fixa. `WIP`:
  sem backend no cliente.

## Acessibilidade

- Título de seção com hierarquia correta.
- Setas de paginação e "Ver tudo" com nomes acessíveis.
- Tabela de faixas segue o padrão de linha de faixa.
