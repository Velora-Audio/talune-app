# Status do Protocolo

Data: 2026-11-14.

## Feito

- Protocolo v1.25 (`PROTOCOL_MINOR` = 25, crate 1.1.0), aditivo, wire aprovada pelo dono em 2026-11-14. `ScrobbleStatus` ganha `pending?` e `enabled?`; `settings.get`/`settings.set` aceitam `scrobble.enabled` (padrão `false`); `FakeDaemon` e fixtures acompanham o fluxo desktop `auth.getToken` (`verification_uri` com `api_key` + request `token`, sem segredo e sem callback); schema atualizado. Compatível: engine e cliente v1.24 ignoram os campos novos (R8). Tag `v1.25.0` só o dono cria.
- Protocolo v1.24 (`PROTOCOL_MINOR` = 24, crate 1.0.0), aditivo. `QueueShuffleScope` ganha `container?` (fixa o item em `albums`, `artists` e `playlists`; nos demais responde `invalid_request`); `PlayParams` ganha `scope?` (`tracks` vazio é válido com `scope`); `QueueSnapshot` ganha `scope?` (informativo, suficiente para refazer a escolha). `FakeDaemon` resolve o item fixo, valida o escopo, mantém a fila para `queue.get`/`queue.unshuffle` e aplica `play` com escopo. Compatível: engine e cliente v1.23 ignoram os campos novos (R8). Spec em `docs/specs/2026-11-11-v1-24-shuffle-por-contexto.md` (fatia shuffle; `queue.append`, `queue.set` preservando shuffle, `sort` em `library.recentAlbums` e `kind` em `search` seguem pendentes). Tag `v1.24.0` só o dono cria.

## Feito

- Protocolo v1.23 (`PROTOCOL_MINOR` = 23, crate 1.0.0), aditivo, decisão do dono em 2026-11-11. `saved?` em `track.started` e no `status`, do espelho local: `true`/`false` quando o core sabe, ausente quando não sabe. Sem o campo a UI mantém o comportamento atual (R8); engine e cliente antigos seguem válidos. 62 métodos, 14 eventos, schema, fixtures, `FakeDaemon` e testes. Tag `v1.23.0` só o dono cria. Spec em `docs/specs/2026-11-11-v1-23.md`.
- `CollectionFeedParams::is_valid` (2026-11-10). O params do `collection.feed`
  valida o limite 1–100 pelo próprio tipo, como `LibraryHistoryParams` e
  `LibraryRecentAlbumsParams`; o `FakeDaemon` usa o método em vez do
  `valid_limit` solto. `tests/collection_feed.rs` cobre o padrão, os limites 1
  e 100 e a recusa de 0 e 101.
- Protocolo v1.22 (`PROTOCOL_MINOR` = 22, crate 0.20.0), aditivo, decisão do
  dono em 2026-11-10. Entra `collection.feed { limit? }` sob a capability
  `collection.feed`: `CollectionFeedResult` com `entries` de `occurred_at`,
  `seen` e `CatalogItem` de lançamento ou mix, mais `unseen_total`. Atividade
  desconhecida ou sem parse é pulada, lista vazia não é erro e sem sessão o
  método responde `unauthorized`. Sem cursor porque a origem não expõe página.
  62 métodos, 14 eventos, schema, fixtures, `FakeDaemon` e
  `tests/collection_feed.rs`. Tag `v1.22.0` só o dono cria. Spec em
  `docs/specs/2026-11-10-v1-22.md`.
- Protocolo v1.21 (`PROTOCOL_MINOR` = 21, crate 0.19.0), aditivo, pedido do
  dono em 2026-11-09. Entra `collection.mixes { limit?, cursor? }` sob a
  capability `collection.mixes`: `CatalogPage` com seções `mix_list` dos mixes
  pessoais e favoritos do usuário, item `playlist`/`mix` e capa em ticket.
  Rádio não entra porque a fonte não tem rádio salvo. 61 métodos, 14 eventos,
  schema, fixtures, `FakeDaemon` e `tests/collection_mixes.rs`. Tag `v1.21.0` só
  o dono cria. Spec em `docs/specs/2026-11-09-v1-21.md`.
- Protocolo v1.20 (`PROTOCOL_MINOR` = 20, crate 0.18.0), aditivo, aprovado pelo
  dono em 2026-11-09. Entram `library.history` (histórico por execução, cursor
  opaco), `library.recentAlbums` (lista única de álbuns salvos ou com faixa
  curtida, `album_saved` e `tracks?`) e o evento `library.historyChanged`, sob a
  capability `library`. 60 métodos, 14 eventos, schema, fixtures, `FakeDaemon` e
  testes. Tag `v1.20.0` só o dono cria. Spec em `docs/specs/2026-11-09-v1-20.md`.
- Protocolo v1.19 (`PROTOCOL_MINOR` = 19, crate 0.17.0), aditivo, pacote único
  aprovado pelo dono em 2026-11-09. Entram `cache.*` com `scope` (`audio`,
  `covers`) e `cover.cache_budget_mb`; `cover.quality` depreciada devolve e
  aplica `maximum`, e `image.get`/`video.get` usam sempre 1280;
  `CatalogItem.saved?`, seções `latest_release`, `videos` e `similar_videos`,
  `library.save`/`library.remove` (capability `library.write`);
  `catalog.albumCredits`; `library.recents` com `play_count`, `subtitle?` e
  `image_id?`, `library.recentsRemove` e evento `library.recentsChanged`;
  `library_kinds` `mixes`/`videos`, `LibraryQueryParams.downloaded?` e
  `collection.saveLater*`/`collection.purchases` (capability
  `collection.extras`); `CatalogPage.feeds?`; `catalog.explore`,
  `catalog.video` e `scrobble.*` (capability `scrobble`). 58 métodos, 13 eventos,
  schema, fixtures, `FakeDaemon` e testes. Tag `v1.19.0` só o dono cria. Spec em
  `docs/specs/2026-11-09-v1-19.md`.
- Protocolo v1.18 (`PROTOCOL_MINOR` = 18, crate 0.16.0), aditivo, bump MINOR
  aprovado pelo dono em 2026-11-08. `image.get` (capability `images`) e
  `video.get` (capability `videos`) entregam bytes de capa e de capa animada
  por id opaco; `CatalogItem.video_cover_id?`; `settings.get` e `settings.set`
  (capability `settings`) valem para `cover.quality` e `cover.animated`;
  schema, fixtures, `FakeDaemon` e testes (`tests/image_get.rs`,
  `tests/video_get.rs`). Tag `v1.18.0` só o dono cria. Spec em
  `docs/specs/2026-11-08-v1-18-image-get.md`.
- Protocolo v1.17 (`PROTOCOL_MINOR` = 17, crate 0.15.0), aditivo. `queue.shuffle`
  aceita `pivot: null` explícito (sem âncora); `quality_tiers::HI_RES_192`
  (`hi_res_192`) para 24 bits e 176,4 kHz ou mais; `CatalogItem.quality_tier?`;
  `TrackDetail` ganha `artist_id?`, `album_id?`, `artists?` e `qualities?`;
  `play` ganha `shuffle?`. Tag `v1.17.0` só
  o dono cria. Spec em `docs/specs/2026-11-08-v1-17-player-links-shuffle-quality.md`.
- Protocolo v1.16 (`PROTOCOL_MINOR` = 16, crate 0.14.0), aditivo.
  `mute.set` adicionado; `status` ganha `muted`, `quality_requested`,
  `volume_locked` e `volume_lock_reason`; `playback.state` ganha `volume` e
  `muted`; `play` ganha `index`; `hello` ganha `qualities` e `repeat_modes`;
  reversão de `b62fc15` (`MQA` recusado). Tag `v1.16.0` só o dono cria. Spec em
  `docs/specs/2026-11-08-v1-16-player-gaps.md`.
- Protocolo v1.15 (`PROTOCOL_MINOR` = 15, crate 0.13.0), aditivo.
  `catalog.home` ganha `feed?` (`for_you` padrão, `editorial`, `uploads`),
  preservado sem normalização quando desconhecido — o core responde
  `invalid_request`. O servidor anuncia sempre `catalog.feeds`. Entram
  `section_layouts::COMPACT` e `section_kinds::RECENTLY_PLAYED`. Fixture
  fictício `responses/catalog.home.editorial.json`. Sem método, enum fechado
  ou `PlaySource` novo. Tag `v1.15.0` só o dono cria.
- Protocolo v1.14 (`PROTOCOL_MINOR` = 14, crate 0.12.0), aditivo. `AuthState`
  ganha `profile?` (`UserProfile` tudo opcional: `username?`,
  `first_name?`, `last_name?`, `display_name?`, `email?`,
  `email_verified?`, `artist_id?`); `display_name` é derivado no core e a UI
  nunca infere nome. Schema ganha `$defs/userProfile` (`string|null` por
  campo, sem `minLength` restritivo). Fixtures fictícios (`ouvinte42` /
  `Ouvinte Silva`) em `auth.status`, `auth.complete` e
  `auth.changed.logged_in`; `FakeDaemon` devolve profile logado e ausente
  deslogado. Gate: cliente só lê `profile` com `hello.protocol.minor >= 14`.
  Tag `v1.14.0` só o dono cria. Spec em
  [specs/2026-11-06-auth-user-profile.md](specs/2026-11-06-auth-user-profile.md).
- Protocolo v1.13 (`PROTOCOL_MINOR` = 13, crate 0.11.0), aditivo. Entra
  `repeat.set { mode }` (`Off`, `All`, `One`), com eco em `status.repeat` e
  `playback.state.repeat?`. O resultado de `track` vira `TrackDetail` tipado;
  `track.started` ganha metadados opcionais (`title`, `artist`, `album`,
  `image_id`, `duration_ms`). `status` e `track.started` ganham `output?`
  (formato negociado), `converted?` e `fallback?` sem `message`. `queue.shuffle`
  ganha `scope?` (`tracks`, `favorites`, `albums`, `artists`, `playlists`), com
  `source` obrigatório na resposta. 40 métodos e 12 eventos. Spec na
  unificada da barra do player (`docs/specs/2026-11-05-v1-13-barra-player-unificada.md`).
- Tipos de params para `play`, `seek`, `queue.set`, `volume.set`,
  `quality.set`, `device.select` e `exclusive.set` em `payloads`, provados por
  round-trip de fixture; `event.seq` especificado como contínuo quando o
  servidor filtra família; `quality_tier` documentado como `resolved_tier`
  (`served_tier` vence, formato como fallback) e o paliativo `seed = 0` do
  `sort=random` registrado com a recomendação de `seed` opcional aditiva.
  A wire continua v1.12. Spec em
  [specs/2026-11-04-params-and-seq.md](specs/2026-11-04-params-and-seq.md).
- Schema v1 fecha o conjunto de métodos: todo nome de `methods::ALL` tem ramo
  de request e response, método sem ramo declarado é inválido e `quality.set`
  tem params no schema. `tests/schema.rs` trava a paridade; nenhum método,
  campo ou evento novo entra.
- Protocolo v1.12 (`PROTOCOL_MINOR` = 12, crate 0.10.0), aditivo. `quality.set
  { quality }` recarrega a faixa atual na nova qualidade e na mesma posição;
  `HI_RES` é alias de `HI_RES_LOSSLESS` e valor desconhecido responde
  `invalid_request`. Resultado vazio; a troca sai em `track.started` e
  `playback.state`. Spec em
  [specs/2026-11-02-quality-set.md](specs/2026-11-02-quality-set.md).
- Protocolo v1.11 (`PROTOCOL_MINOR` = 11, crate 0.9.0), aditivo. `play` e
  `queue.set` ganham `source` opcional (origem da fila: `kind`, `title`,
  `item_type`, `item_id`), ecoado em `queue.get`, `queue.shuffle`,
  `queue.unshuffle`, `playback.state` e `status`. `status` e `track.started`
  ganham `quality_tier` e `quality_label` derivados no core do formato
  negociado. `volume.set` ganha `force` e o snapshot devolve `volume_forced`.
  Spec em
  [specs/2026-11-02-playback-source-quality.md](specs/2026-11-02-playback-source-quality.md).
- Envelope v1 em Rust e schema JSON v1.
- Protocolo v1.10 (`PROTOCOL_MINOR` = 10, crate 0.8.0), aditivo. Entraram
  `queue.shuffle { seed?, pivot? }` e `queue.unshuffle {}`, com
  `tracks`, `index`, `seed` e `shuffled` no resultado e payloads
  `QueueShuffleParams`, `QueueSnapshot`, `QueueShuffleResult` e
  `QueueUnshuffleResult`. `queue.get` aceita `seed` e `shuffled` opcionais.
  38 métodos e 12 eventos. Spec em
  [specs/2026-11-01-queue-shuffle.md](specs/2026-11-01-queue-shuffle.md).
- Protocolo v1.9 (`PROTOCOL_MINOR` = 9, crate 0.7.0), aditivo. `search` ganha
  `scope` (`catalog` ou `library`), `types`, `sort`, `reverse` e `filters`
  (`favorites`, `downloaded`, `hires`, `label`, `artist_id`, `genre`), com
  payloads `SearchParams` e `SearchFilters`, módulos `search_scopes`,
  `search_types`, `search_sorts` e `search_limits`. O resultado continua
  `SearchResults`. 36 métodos e 12 eventos. Spec em
  [specs/2026-11-01-search-scope-filters.md](specs/2026-11-01-search-scope-filters.md).
- Protocolo v1.8 (`PROTOCOL_MINOR` = 8, crate 0.6.0), aditivo. Entrou
  `library.query { kind, limit?, offset?, sort? }` com resultado
  `{ items, total }`, a capability `library` passa a cobrir listagem e o evento
  `playback.state` ganha `position_ms` e `duration_ms` opcionais. 36 métodos e
  12 eventos. Spec em
  [specs/2026-11-01-library-query.md](specs/2026-11-01-library-query.md).
- Protocolo v1.7 (`PROTOCOL_MINOR` = 7, crate 0.5.0), aditivo. Entrou o login
  externo PKCE: capability `auth.external`, `auth.login` com `flow: "external"`
  (URL de autorização S256, `user_code` vazio, `interval` 0) e o método
  `auth.complete { login_id, callback_url }` com resposta `AuthState`, com
  `FakeDaemon` e fixtures. 35 métodos e 12 eventos. Spec em
  [specs/2026-11-01-auth-external.md](specs/2026-11-01-auth-external.md).
- Transporte registrado: contrato único, IPC no Windows e core no processo no
  mobile, atrás do plugin do `talune-client`; não há FFI/UniFFI. O wire não muda
  por causa do transporte. Paridade em [transport-ipc.md](specs/transport-ipc.md)
  e no registro histórico [transport-ffi.md](specs/transport-ffi.md); decisão nos
  ADR 0002 e 0004 da raiz e na ADR 0016 do core, emendada.
- Protocolo v1.6 (`PROTOCOL_MINOR` = 6, crate 0.4.0), aditivo. Entrou a
  descoberta de catálogo sem login: `catalog.home`, `catalog.artist`,
  `catalog.album`, `catalog.playlist` e `catalog.more`, capabilities
  `catalog.browse` e `catalog.guest`, `search.sections` opcional, com
  `FakeDaemon` e fixtures. 34 métodos e 12 eventos. Spec em
  [specs/2026-10-31-catalog-browse.md](specs/2026-10-31-catalog-browse.md).
- Protocolo v1.5 (`PROTOCOL_MINOR` = 5, crate 0.3.0), aditivo. Entrou o device
  flow: `auth.login`, `auth.logout`, evento `auth.changed` e capabilities
  `auth` e `auth.device`, com `FakeDaemon` e fixtures. 29 métodos e 12 eventos.
- `response.method` opcional; `event.seq` e `status.seq` opcionais.
- 27 métodos com request e response fixture: os 25 da v1.3 mais `volume.set` e
  `previous`.
- 11 eventos com fixture em `fixtures/events/`.
- Schema valida request por método e response pelo `method`, sem tornar
  `method` obrigatório.
- Compatibilidade v1.0–v1.9: fixtures em `fixtures/compat/` e campos antigos
  continuam parseando.
- `FakeDaemon` em `src/fake.rs`, feature `fake`, com testes de integração.
- Validação recursiva de `fixtures/**/*.json` no CI via
  `scripts/validate_fixtures.py`.
- `Quality::Unknown` fora do teto e da seleção automática; ordem, `min` e
  `highest` documentados.
- Códigos de qualidade e negação abertos no wire; valor desconhecido é
  preservado.
- Payloads tipados no módulo `payloads`; eventos de device e negação de
  playback.
- 74 definições no schema; 162 fixtures.
- Testes: 17 unitários + 105 de contrato + 4 de cobertura; 36 de fake com
  `--features fake`, 19 de round-trip de params e 5 de schema. Total 150 sem
  feature e 186 com feature.
- CI em Ubuntu e Windows: fmt, clippy, test, test-fake, clippy-fake e schema.
- Merge de `feat/protocol-v1.4-community` na `main` e push para `origin/main`
  em 2026-10-31; a tag `v1.4.0` não foi criada e não será retroativa (ADR 0003
  da raiz).

## Topologia (2026-11-04)

- Cliente único: Svelte 5 com runes sobre Tauri 2 em Windows 11, macOS 13+,
  Android, iOS 16.4+ e Android TV. Os quatro clientes nativos anteriores estão
  arquivados.
- Consumidores do contrato: `talune-core` (transporte e despacho),
  `talune-audio` (servidor do pipe e áudio nativo) e `talune-client` (shell, UI,
  composition root e áudio de mobile).
- FFI/UniFFI não será criado. A spec [transport-ffi.md](specs/transport-ffi.md)
  fica como registro histórico.

## Não feito

- Loopback e deep link do login externo; o contrato usa redirect externo e
  colagem da URL final.
- Métodos de catálogo do usuário (favoritos, biblioteca, mixes, vídeo).
- Implementação de `settings.get` e `settings.set` no despacho e no root;
  `volume.set` já é atendido, com `force` desde a v1.11.
- Adoção de `status.seq` no despacho e no root; `response.method` e `event.seq`
  já são emitidos pelo daemon.
- Teste de framing de 8 MiB no protocolo (fica no transporte).
- Matriz automatizada de compatibilidade core x cliente.

## Pendências

- Planejado (sem implementação), decisão do dono em 2026-11-11: restante da
  wire 1.24 aditiva (`queue.append`, `queue.set` preservando shuffle, `sort`
  em `library.recentAlbums` e `kind` em `search`). A fatia de shuffle desta
  branch (`container`, `scope` em `play` e no snapshot) está implementada.
  Revisa a spec de 2026-11-02. Spec em
  `docs/specs/2026-11-11-v1-24-shuffle-por-contexto.md`; mapa em
  `docs/specs/2026-11-11-mapa-gestao-biblioteca.md` da raiz.
- As perguntas abertas da v1.13 seguem com o dono (seção 8 da spec unificada da barra do player):
  `next` manual em `One`, regra do `previous` de 3 s (efeito no core, fora
  deste repo), aperto do `track`, `bit_perfect` sem volume/tier, igualdade no
  CoreAudio, repeat sem persistência, escopo nesta minor e tag após os aceites.
- Paginação de `search` e fonte estável para `filters.genre`; o v1.9 não tem
  `offset`/cursor e o gênero é reservado.
- Implementar no despacho e no root os métodos aditivos restantes e
  `status.seq`; `response.method` e `event.seq` já são emitidos.
- Tags retroativas não são criadas (ADR 0003 da raiz). A próxima tag nomeia a
  wire vigente e exige entrada de release no `CHANGELOG.md` com a versão do
  crate.
- Resolver as decisões em aberto da spec de login externo, em especial loopback
  e cancelamento no meio da troca do `code`.
- Resolver as decisões em aberto da spec de catálogo, em especial a fonte de
  `popular_artists` sem login e a serialização de requests por conexão.
- Fiar a validação de `status`/`auth.status` ao servidor real.
- Adicionar testes de conformidade do core contra `FakeDaemon`.
- Linux: só o contrato IPC está definido; não é alvo do programa 0.1.
