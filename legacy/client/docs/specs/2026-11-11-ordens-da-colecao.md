# Ordens da Coleção por grupo (2026-11-11)

Data: 2026-11-11. Repo: `talune-client`. Wire: sem bump.

## 1. Objetivo

Cada grupo da Coleção oferece só as ordens que o contrato aceita, na ordem
pedida pelo dono, num menu de reticências com a ordem atual marcada. Músicas
ganha Reproduzir e Aleatório pelo Tocador, sem sortear na UI.

## 2. O que o contrato aceita

`talune-protocol` (`library_sorts`): `added`, `alphabetical`, `release` e
`artist`. O core (`talune-library`, `LibrarySort::parse`) degrada sort
desconhecido para `added`; o despacho (`library.rs`) repassa o `sort` sem
validar por grupo. "Atualizada", "mais ouvido" e tipo de mix não existem no
contrato e não aparecem.

## 3. Regra por grupo

| Grupo | Sorts, na ordem do menu |
| --- | --- |
| Álbuns | Data de adição, A–Z, Artista, Lançamento |
| Artistas | Data de adição, A–Z |
| Músicas | Data de adição, A–Z, Artista |
| Playlists | Data de adição, A–Z |
| Vídeos, Compras, Salvar para depois, Baixados | Sem ordem (sem método no contrato) |

A hub não ordena: os carrosséis usam sempre `added` com limite 10. Trocar de
grupo com a ordem atual fora do tipo cai em Data de adição, como o core
degrada sort desconhecido.

## 4. Exceção pedida pelo dono

Os títulos dos grupos seguem visíveis em `h2` e cada listagem abre o menu de
ordenação pelo botão de reticências (`aria-label="Ordenar <grupo>"`,
`aria-haspopup="menu"`), em vez do select anterior. O item atual usa
`menuitemradio` com `aria-checked`, pelo `selecionado` do `MenuContexto`.

## 5. Músicas: Reproduzir e Aleatório

Os dois botões chamam `reproduzirFaixas` (`src/lib/colecaoTocar.ts`) com a
lista na ordem recebida: Reproduzir vai por `tocarLista` do índice 0 e
Aleatório por `tocarEmbaralhado`, com origem `{ kind: 'library', title:
'Músicas' }`. A UI nunca embaralha; o core decide a ordem. Sem faixas, o
tocador nem é chamado.

Antes de chamar, `reproduzirColecaoCompleta` pagina `library.query` (kind
`tracks`, mesmo sort da listagem) até o total, com dedupe por id: a fila é a
coleção inteira, não só a página visível. A fila explícita não tem o teto de
100 do sorteio por escopo; a semântica de escopo por origem está em
`2026-11-11-escopo-do-shuffle.md`.

Nota: os botões moram só em Músicas. A hub, a grade de Adições recentes e as
listagens que não são Faixas ficam sem Reproduzir/Aleatório por decisão do
dono, travada por teste nos grupos G1 a G3 da spec do shuffle (§9); a fonte da
Coleção segue sem chamar o catálogo.

## 6. Gaps

`library.query` não devolve título do álbum nem data de adição por faixa, por
isso Músicas não mostra essas colunas. A ordem artista em Álbuns e Músicas
vale pelo campo `artist` do item.
