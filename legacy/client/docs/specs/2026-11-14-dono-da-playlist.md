# Dono da playlist no cabeçalho e na linha

Data: 2026-11-14. Branch: `feat/settings-scrobble-colecao`. Item 5 do briefing.

## Objetivo

Playlists exibiam "TIDAL" (ou nada) no lugar do dono/criador. Rastrear de onde
o dono viria, exibir o que o contrato entrega e não inventar o que não vem.

## O que o contrato entrega

O dono existe no wire. O core preenche `subtitle` do item de catálogo com
`playlist_owner` (`talune-core/crates/talune-api/src/catalog.rs:1701`), aplicado
no mapeamento de item `PLAYLIST` (linha 1878) e na busca (`search.rs:482`):

- USER/PUBLIC com `creator.name` (ou `creators[].name`): nome do criador,
  aparado;
- EDITORIAL sem nome de criador: `"TIDAL"` (dono editorial honesto, travado
  por `editorial_playlist_without_creator_name_is_tidal`);
- ARTIST: `promotedArtists[].name`;
- USER/PUBLIC sem nome de criador: `null` (dono desconhecido — honesto).

O `CatalogDetailItem.subtitle` do shell (`src-tauri/src/commands/mod.rs:269`)
passa o campo intacto (`src-tauri/src/engine.rs:1602`) e o DTO do cliente
(`src/lib/ipc/types.ts`) o declara. O fixture `catalog.playlist.json` do
protocolo carrega `subtitle`. Nenhum bump de wire é necessário.

## Onde o cliente errava

1. `src/routes/Detail.svelte` — cabeçalho:
   `artista={itemPrincipal?.subtitle ?? t(dicio, 'detalhe.varios-artistas')}`.
   Sem dono no wire (USER/PUBLIC sem criador) a UI inventava "Vários Artistas"
   para uma playlist — inferência de campo, contra a regra R1 do ADR 0005
   (campo ausente desabilita, nunca se simula). "TIDAL" em editorial era dado
   legítimo do wire, não bug do cliente.
2. `src/routes/Detail.svelte` — rodapé: o bloco de copyright
   (`nomeCopyright = itemPrincipal?.subtitle ?? 'Talune'`) valia para
   `!ehArtista && itemPrincipal`, incluindo playlist: o dono (ou "Talune"
   inventado) virava "© 2026 <dono>". Copyright é dado de álbum.
3. `src/components/comum/CabecalhoAlbum.svelte` — a `.linha-artista` montava
   sempre, então sem dono renderizava `<span>` vazio.

Aba Playlists da Coleção (`src/routes/Library.svelte:921`) já exibia
`item.subtitle` na linha; nada a mudar no cliente.

## Mudanças no cliente

- `Detail.svelte`: `artistaDoCabecalho` derivado — playlist exibe o
  `subtitle` do wire e string vazia quando o wire manda `null`; álbum mantém o
  fallback existente. Rodapé de copyright restrito a `ehAlbum`.
- `CabecalhoAlbum.svelte`: `.linha-artista` só monta com `artista` não vazio.

Sem texto novo de i18n: sem dono, nada é exibido (fallback honesto), e com dono
o texto vem do wire. Testes: render em `CabecalhoAlbum.test.ts` (dono mostrado;
linha ausente sem dono) e tripwire em `Detail.test.ts` (sem fallback inventado;
copyright só no álbum). Vermelho provado antes da implementação.

## Gap no core (somente leitura nesta fatia)

A linha da Coleção fica sem dono porque a sincronização de favoritos não o
grava: em `talune-core/crates/talune-library/src/lib.rs:1618`, `subtitle(kind,
item)` devolve `String::new()` para `kind == "playlist"` e o `creator.name`
presente na resposta de `favorite_playlists` (`talune-api/src/v1.rs:384`) é
descartado; a consulta depois lê a coluna vazia (linha 1422) e publica
`subtitle: null`.

Proposta ao `talune-core` (sem mudança de contrato): no sync de favoritos,
preencher `subtitle` de playlist com o mesmo critério de `playlist_owner`
(`creator.name`, `creators[].name`, "TIDAL" em editorial sem nome). Com isso,
aba Playlists, busca em library e linhas de recentes exibem o dono sem
qualquer inferência na UI. O cliente não muda.

## Gate

`npm run check`, `npm run test` e `npm run lint:css` na saída do status.
Não rodou: app Tauri em execução; Rust do cliente e do core não tocados.
