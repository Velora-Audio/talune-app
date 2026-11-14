# Play em Tocados recentes e Adições recentes

Data: 2026-11-14. Alvo: `release/1.1.0`. Só UI; sem mudança de contrato, core,
shell ou wire.

## 1. Mudança

- Cada linha de "Tocados recentemente" na barra ganha botão de play com nome
  acessível (`comum.reproduzir-titulo`, já nos 3 dicionários), visível no
  hover/foco (sempre no toque), com foco visível e escondido com o rail
  recolhido. O clique toca pela fila existente — `catalogAlbum`,
  `catalogArtist` ou `catalogPlaylist` mais `tocarLista` com
  `origemDaColecao` — e cai no detalhe em falha ou lista vazia.
- `ItemRecente` passa a carregar o `itemId` do core (antes só a chave
  composta e a rota); a rota segue a fonte de navegação, o id a fonte da fila.
- Cada cartão de `/library/recentes` ganha `aoTocar`: álbum salvo toca o
  álbum completo pelo catálogo; parcial toca só as faixas curtidas da entrada
  (`idsParaTocarRecente`, sem reordenar nem filtrar exibição).
- `LibraryRecenteAlbum` já tocava (cabeçalho e faixas); sem mudança.

## 2. Sem regra nova na UI

- Mix viaja como playlist no contrato: nenhuma intenção nova foi necessária.
- `itemType` fora de álbum/artista/playlist segue descartado na barra. A UI
  não mapeia `mix` para `playlist` nem inventa tipo (R1/R5 do ADR 0005); se o
  core mandar um tipo novo, vira pendência de contrato.
- Sem `tocarEmbaralhado` e sem Reproduzir/Aleatório em massa: a trava de
  escopo do shuffle (G1–G3 de `2026-11-11-escopo-do-shuffle.md`) segue valendo;
  play por cartão não é shuffle.

## 3. Verificação

Vermelho primeiro em `recentes.test.ts` (`itemId`), `Sidebar.test.ts`
(botão, nome acessível, fiação) e `LibraryRecentes.test.ts` (botão por
cartão, `idsParaTocarRecente`).

## 4. Pendências

- Validar no app real o toque a partir da barra e dos cartões.
- Foco por setas da barra cobre só links; o botão de play entra pela ordem
  de tab.
