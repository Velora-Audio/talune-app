# Salvar playlist no detalhe (2026-11-11)

Data: 2026-11-11. Repo: `talune-client`. Wire: 1.23, sem bump.

## 1. Objetivo

O detalhe da playlist ganha o coração que salva a playlist na coleção do
TIDAL, com o mesmo gesto do TIDAL e da referência tidalfast: alternar salva ou
remove, mostra o estado na hora e falha sem sessão vira convite de login, nunca
erro cru. Nenhum método novo no contrato: `library.save`/`library.remove` com
`kind: "playlist"` já existem e já resolvem `uuid` no core.

## 2. Como o TIDAL salva playlist

Playlist usa id `uuid`, nunca numérico. Os endpoints observados (espelhados no
`talune-api`, sem segredo na wire):

| Caso | Método | Caminho |
| --- | --- | --- |
| Salvar playlist | `PUT` | `/v2/my-collection/playlists/folders/add-favorites?folderId=root&uuids=<uuid>` |
| Remover playlist | `PUT` | `/v2/my-collection/playlists/folders/remove` com `trns=trn:playlist:<uuid>` |
| Salvar mix | `PUT` | `/v2/favorites/mixes/add?mixIds=<id>&onArtifactNotFound=FAIL` |
| Remover mix | `PUT` | `/v2/favorites/mixes/remove?mixIds=<id>` |
| Faixa, álbum, artista, vídeo | `POST`/`DELETE` | `/v1/users/<userId>/favorites/<segmento>` (`trackIds=` no plural, com queda para o singular; remoção por `.../<segmento>/<id>`) |

Mix é playlist com id de 30 hexadecimais; o core decide o caminho só pelo
formato do id. Sem sessão, o despacho responde `unauthorized` antes de
qualquer rede. O espelho SQLite (`mark_saved`) grava depois da rede vencer.

## 3. Como a referência monta na UI

Leitura comportamental da referência tidalfast (sem copiar código):

- Coração com `aria-pressed` na barra e nas linhas; rótulo alterna entre
  adicionar e remover dos favoritos.
- Menu de contexto com "Add to My Collection"/"Remove from My Collection",
  lido do conjunto salvo em memória (`is_saved`); item desconhecido dispara
  uma leitura sob demanda ao abrir o menu.
- Alternância otimista: o estado troca na hora e confirma com toast; escrita
  de playlist sem confirmação do serviço entra em rechecagem silenciosa.
- Atalho de teclado alterna o item em reprodução.

## 4. O que o Talune já tinha por camada

| Camada | Estado |
| --- | --- |
| Protocolo | Pronto. `library_save_kinds` inclui `playlist`; métodos `library.save`/`library.remove`, capability `library.write` e fixtures genéricas. Nenhum campo novo, sem bump. |
| Core | Pronto. `talune-engine-dispatch/src/library.rs` valida `kind` e `id` (`is_valid_id` aceita o `uuid` com traços), exige sessão (`unauthorized`) e delega a `V1Client::add_favorite`/`remove_favorite`, que roteiam playlist e mix para a coleção v2. Testes com fetcher injetado cobrem playlist comum e mix. |
| Shell | Pronto. `library_save`/`library_remove` 1:1 com o wire, fake atrás de `TALUNE_FAKE=1`, `allow-library-save`/`allow-library-remove` e DTO sem segredo. |
| UI | Faltava tudo: `Detail.svelte` nunca passava `aoFavoritar` ao `CabecalhoAlbum`, o botão do cabeçalho era estático (sem pressionado nem desabilitado) e `CatalogDetailItem` nem declarava `saved`. |

## 5. Mudança de UI

- `Detail.svelte`: só quando o detalhe é playlist, o cabeçalho recebe
  `aoFavoritar` com `salvos.alternar('playlist', id, item.saved ?? false)`.
  Base é o `saved` do contrato; a resposta do core vence nas chamadas
  seguintes; clique duplo é ignorado enquanto pendente.
- `CabecalhoAlbum.svelte`: `favoritado` (pressionado, rótulo de remover,
  accent e coração preenchido), `favoritarDesabilitado` (pendente ou sem id)
  e `favoritarMotivo` (título). Sem `aoFavoritar`, nada muda para álbum.
- `salvos.svelte.ts`: expõe `codigo` (de `codigoDoErro`) ao lado de `erro`,
  limpo no sucesso e no `esquecer`. O detalhe mostra convite (`#/auth`) só
  quando a tentativa atual devolve `unauthorized`; outro erro vira texto com
  `role="alert"`. Tentativas zeram a cada navegação.
- `CatalogDetailItem.saved?: boolean | null`: o core já envia (espelho
  local); o DTO só não declarava.

## 6. Fora do escopo

- Menu de contexto no detalhe e nas grades da Coleção (só Músicas tem
  `MenuContexto` hoje); coração em cartão de playlist.
- Criar, editar, ordenar ou mover playlist (precisa de ETag; fila registrada
  no core em `2026-11-10-fila-offline-favoritar.md`).
- Coração no cabeçalho de álbum e artista (slot existe, ninguém usa).

## 7. Verificação

```powershell
npm run check
npm run test
npm run lint:css
npm run build
```

Rust do `src-tauri` não foi tocado. App real e rede ficam com o dono:
abrir `#/detail/<uuid>?tipo=playlist`, alternar o coração, recarregar e ver o
estado; repetir sem sessão e ver o convite.
