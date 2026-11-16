# Play uniforme na hub da coleção

Data: 2026-11-16. Repo: `talune-client`. Só UI; sem mudança de contrato, core,
shell ou wire. Base: `2026-11-09-colecao-hub-e-playlists-na-barra.md` §2,
`2026-11-14-play-nos-tocados-recentes.md`.

## 1. Regra

O play segue o **tipo do item**, nunca a superfície: álbum toca o disco,
artista toca pelo catálogo, playlist toca a playlist, faixa entra na fila do
grupo com `ORIGEM_MUSICAS`, e adição recente salva toca o disco / parcial toca
só as curtidas (`idsParaTocarRecente`). A elegibilidade vem de dado do core
(`albumSaved`, `tracks`, `type`); a UI só fia a intenção (R1/R2).

## 2. Implementação

- `src/lib/tocarCartao.ts` (novo): `tocarItemDeColecao` (detalhe por tipo via
  `faixasDoDetalhe` + `origemDaColecao` + `tocarLista`, fallback `aoFalhar`) e
  `tocarEntradaDeRecentes` (embrulha `reproduzirEntradaRecente`). A hub não
  importa `catalogAlbum`/`catalogArtist`/`catalogPlaylist` (tripwire de
  `Library.test.ts`).
- `Library.svelte`: `tocarRecente` (lookup em `recentesAlbum.entradas`; sem
  entrada, sem fila — R8) e `tocarGrupo` (só álbum/artista/playlist; outro tipo
  não toca). `faixas` mantém `tocarHub`.
- Fallback é abrir o destino do clique (`abrirRecente`/`abrirHub`), mesmo
  contrato da barra antes da unificação de 2026-11-16 (erro inline ficou na
  barra e nos recentes; a hub abre o detalhe).

## 3. Testes

- `tocarCartao.test.ts`: álbum/artista/playlist usam o próprio detalhe; vazio,
  fila recusada e catálogo em falha chamam o fallback; parcial usa só curtidas.
- `Library.test.ts`: um play por grupo (`Reproduzir …`), sem `Aleatório`;
  tripwire de fonte sem `catalog*` na rota.
