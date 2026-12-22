# Changelog

Todas as mudanças relevantes deste repositório.

Formato: [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/).
Versionamento: [SemVer](https://semver.org/lang/pt-BR/) para o artefato. A tag
`vX.Y.Z` nomeia a wire (`MAJOR.MINOR`); o terceiro número é sempre `0`. A versão
do crate aparece em cada entrada. Regra no ADR 0003 da raiz.

## [1.1.0] - 2026-11-14

Wire 1.25, crate 1.1.0. A tag `v1.25.0` nomeia a wire; o crate 1.1.0 aparece no `Cargo.toml` e nesta entrada (o dono cria a tag).

### Added

- Protocolo v1.25 (`PROTOCOL_MINOR` = 25, crate 1.1.0), aditivo: scrobble Last.fm em fluxo desktop. Wire aprovada pelo dono em 2026-11-14.
  - `ScrobbleStatus.pending?` (itens na fila) e `ScrobbleStatus.enabled?` (opt-in `scrobble.enabled`, padrão `false`); `connected`/`username` inalterados.
  - `scrobble.*` e capability `scrobble` inalterados; `FakeDaemon` acompanha o fluxo `auth.getToken` com `verification_uri` desktop (`api_key` + request `token`, sem segredo e sem callback); fixtures de login/status/complete atualizadas; schema atualizado.
- Protocolo v1.24 (`PROTOCOL_MINOR` = 24, crate 1.1.0), aditivo. Spec em `docs/specs/2026-11-11-v1-24-shuffle-por-contexto.md` (fatia shuffle; `queue.append`, `queue.set` preservando shuffle, `sort` em `library.recentAlbums` e `kind` em `search` seguem pendentes).
  - `QueueShuffleScope.container?`: fixa o item em `albums`, `artists` e `playlists`; em `tracks`/`favorites` responde `invalid_request`; item fora da base responde `not_found`.
  - `PlayParams.scope?`: `tracks` vazio é válido com `scope`; monta a fila a partir da base do escopo.
  - `QueueSnapshot.scope?`: informativo, devolvido por `queue.get` e suficiente para refazer a escolha.
  - `FakeDaemon` resolve o item fixo, valida o escopo, mantém a fila para `queue.get`/`queue.unshuffle` e aplica `play` com escopo; fixtures `play.scope.*`, `queue.shuffle.scope.container` e `queue.get.scope` com escopo; schema atualizado. Tag `v1.24.0` só o dono cria.

## [1.23.0] - 2026-11-11

Primeira release 1.0 do produto: wire 1.23, crate 1.0.0. A tag `v1.23.0`
nomeia a wire; o crate 1.0.0 aparece no `Cargo.toml` e nesta entrada. As
crates 0.18.0 a 0.21.0 foram intermediárias.

### Added

- Protocolo v1.23 (`PROTOCOL_MINOR` = 23, crate 1.0.0), aditivo: a faixa atual informa se está salva. Spec em `docs/specs/2026-11-11-v1-23.md`.
  - `saved?` em `track.started` e no `status`: `true` quando a faixa está na biblioteca, `false` quando não está, ausente quando o core não sabe (sem biblioteca ou sem marca no espelho). Engine antiga continua válida (campo ignorado) e cliente antigo ignora o campo (R8). 62 métodos, 14 eventos; schema, fixtures, `FakeDaemon` e `tests/contract.rs`. Tag `v1.23.0` só o dono cria.
- Protocolo v1.22 (`PROTOCOL_MINOR` = 22, crate 0.20.0), aditivo: novidades
  de quem o usuário segue. Spec em `docs/specs/2026-11-10-v1-22.md`.
  - `collection.feed { limit? }` → `CollectionFeedResult { entries,
    unseen_total, images? }`; cada `CollectionFeedEntry` traz `occurred_at`
    (`YYYY-MM-DD`), `seen` e um `CatalogItem` de lançamento (`album` com
    `subtype` `album`/`single`/`ep`/`compilation`) ou de mix (`playlist` com
    `subtype: "mix"` e capa em ticket `t:`). `limit` 1–100, padrão 20.
    Atividade de tipo desconhecido ou sem parse é pulada; lista vazia não é
    erro; sem sessão: `unauthorized`.
  - Params `CollectionFeedParams` sem cursor: a origem não devolve token de
    página, e `is_valid()` valida o limite 1–100 pelo tipo, como os params
    irmãos. Capability `collection.feed`. 62 métodos, 14 eventos; schema,
    fixtures, `FakeDaemon` e `tests/collection_feed.rs`.
- Protocolo v1.21 (`PROTOCOL_MINOR` = 21, crate 0.19.0), aditivo: mixes e
  rádios do usuário numa chamada. Spec em `docs/specs/2026-11-09-v1-21.md`.
  - `collection.mixes { limit?, cursor? }` → `CatalogPage` com seções
    `mix_list`; item `playlist` com `subtype: "mix"` e `image_id` opaco (ticket
    `t:` quando a origem assina a URL). `limit` 1–100, padrão 20; `cursor`
    opaco devolvido em `CatalogSection.next_cursor`. Sem sessão: `unauthorized`.
  - Capability `collection.mixes`. Rádio não é inventado: a página do TIDAL
    entrega mixes pessoais e favoritos, não rádios salvos.
  - Params reaproveitam `SaveLaterListParams` e o resultado reaproveita
    `CatalogPage`; sem tipo novo. 61 métodos, 14 eventos; schema, fixtures,
    `FakeDaemon` e `tests/collection_mixes.rs`.
- Protocolo v1.20 (`PROTOCOL_MINOR` = 20, crate 0.18.0), aditivo: histórico de
  reprodução e adições recentes por álbum. Spec em
  `docs/specs/2026-11-09-v1-20.md`.
  - `library.history { limit?, cursor? }` → `{ items, next_cursor? }`, com
    `HistoryEntry` (`play_id`, `track_id`, `title?`, `artist?`, `album?`,
    `album_id?`, `image_id?`, `duration_ms?`, `played_at`), uma linha por
    execução elegível, mais nova primeiro, cursor opaco.
  - `library.recentAlbums { limit?, offset? }` → `{ items, total }`, com
    `RecentAlbumEntry` (`album`, `album_saved`, `added_at`, `tracks?`): álbum
    salvo ou com faixa curtida, ordenado pela adição mais recente; `tracks` só
    quando o álbum não está salvo.
  - Evento `library.historyChanged {}`.
  - Tipos `LibraryHistoryParams`, `LibraryHistoryResult`,
    `LibraryRecentAlbumsParams` e `LibraryRecentAlbumsResult`. Capability
    `library`. 60 métodos, 14 eventos; schema, fixtures, `FakeDaemon` e
    `tests/history_recent_albums.rs`.
- Protocolo v1.19 (`PROTOCOL_MINOR` = 19, crate 0.17.0), aditivo: capas
  máximas, cache de capas, enriquecimento de artista, créditos, recentes,
  coleção extra, feeds guest, Explorar, vídeo e Last.fm.
  - Capas: `cover.quality` depreciada. `settings.get` devolve sempre
    `"maximum"`; `settings.set` aceita `economy`, `standard`, `high` e
    `maximum`, aplica `maximum` e devolve `"maximum"`. `image.get` e
    `video.get` usam sempre 1280. `cover_settings::DEFAULT_QUALITY` passa a
    `maximum`.
  - Cache de capas: `scope?` em `cache.stats`, `cache.prune` e `cache.clear`
    (`audio` padrão, `covers`), chave `cover.cache_budget_mb`
    (`256`, `1024`, `10240`, `30720`; padrão `1024`), capability
    `cache_covers`. Tipos `CacheScopeParams`, `CacheStatsResult`,
    `CachePruneResult` e `CacheClearResult`.
  - Artista: `CatalogItem.saved?`, `section_kinds::LATEST_RELEASE` e
    `section_kinds::VIDEOS`; `catalog.artist` emite `latest_release`,
    `similar_artists` e `videos`. Métodos `library.save { kind, id }` e
    `library.remove { kind, id }` com `{ kind, id, saved }`, capability
    `library.write`, módulo `library_save_kinds` e `item_types::VIDEO`.
  - Álbum: método `catalog.albumCredits { id }` com `AlbumCredits`
    (`review?`, `roles`, `tracks`), `CreditRole`, `CreditContributor`,
    `TrackCredits` e `AlbumReview`.
  - Recentes: `library.recents` com `RecentsEntry` (`kind`, `title`,
    `subtitle?`, `item_type?`, `item_id?`, `owner?`, `image_id?`,
    `play_count`, `last_played_at`), `library.recentsRemove { kind, item_id }`
    → `{ removed }` e evento `library.recentsChanged {}`. O agregado exclui
    `search`, `library`, `section`, `unknown`, `mix`, `radio` e `video`.
  - Coleção extra: `library_kinds` ganha `mixes` e `videos`;
    `LibraryQueryParams.downloaded?`; `collection.saveLater`,
    `collection.saveLaterAdd`, `collection.saveLaterRemove` e
    `collection.purchases`, capability `collection.extras`.
  - Feeds guest: `CatalogPage.feeds?`; `section_layouts::SHORTCUT` já existia;
    `CatalogItem.subtype = "upload"`.
  - Explorar e vídeo: `catalog.explore`, `catalog.video` e
    `section_kinds::SIMILAR_VIDEOS`. Playback de vídeo e capas da Apple ficam
    fora.
  - Last.fm: `scrobble.status`, `scrobble.login`, `scrobble.complete` e
    `scrobble.logout`, capability `scrobble`; a chave e a sessão nunca cruzam,
    só `connected` e `username?`.
  - Schema, fixtures, `FakeDaemon` e testes novos. Tag `v1.19.0` só o dono
    cria. Spec em `docs/specs/2026-11-09-v1-19.md`.
- Protocolo v1.18 (`PROTOCOL_MINOR` = 18, crate 0.16.0), aditivo: bytes de imagem e de capa animada do catálogo e preferências de capa.
  - Capa animada: método `video.get` (`VideoGetParams { video_id }`, `VideoGetResult { mime, data_base64 }`) e capability `videos`. O tamanho do clipe sai da preferência `cover.quality` no core, nunca do cliente. `video_limits`: escada de 80 a 1280, teto de 4 MiB e `is_video_id`. Fixtures `requests/video.get.json`, `responses/video.get.json`, `responses/video.get.not_found.json`; `FakeDaemon` atende `video.get`.
  - `CatalogItem.video_cover_id` (opcional): UUID de molde da capa animada do álbum. Fixture `responses/catalog.album.video_cover.json`.
  - Preferências de capa por `settings.get` e `settings.set` (capability `settings`), antes `unsupported_method`: chaves `cover.quality` (`economy`, `standard`, `high`, `maximum`; padrão `standard`) e `cover.animated` (bool; padrão `true`) em `cover_settings`. Chave fora dessas segue `unsupported_method`. Tipos `SettingsGetParams`, `SettingsSetParams` e `SettingsValue`; fixtures `settings.get.cover_quality`, `settings.set.cover_animated` e `settings.set.cover_quality.invalid`; `FakeDaemon` guarda os dois valores em memória.
  - Schema: `videoGetParams`, `videoGetResult`, `catalogItem.video_cover_id` e ramos de request e response de `video.get`.
  - Método `image.get` (`ImageGetParams { image_id, size? }`, `ImageGetResult { mime, data_base64 }`) e capability `images`.
  - `image_id` é UUID de molde ou ticket opaco `t:<32 hex>` emitido pelo core; a URL de origem e o token nunca cruzam o fio.
  - `image_limits`: escada de `size` (80 a 1280, padrão 320), teto de 3 MiB de bytes, `is_ticket` e `is_template_id`.
  - Ticket desconhecido ou expirado: `not_found` com `details.reason = "ticket_expired"`.
  - Fixtures `requests/image.get.json`, `requests/image.get.ticket.json`, `responses/image.get.json`, `responses/image.get.ticket_expired.json`; `FakeDaemon` atende `image.get`.
  - Schema: `imageGetParams`, `imageGetResult` e ramos de request e response.

- Protocolo v1.17 (`PROTOCOL_MINOR` = 17, crate 0.15.0), aditivo.
  - Shuffle sem pivô: `queue.shuffle.params.pivot` aceita `null` explícito, distinto de ausente. Ausente mantém o comportamento anterior (a faixa atual ancora quando há reprodução); `null` pede ordem sem âncora, e a primeira faixa varia com a seed. Fixture `requests/queue.shuffle.no-pivot.json`. Tipo Rust: `QueueShuffleParams.pivot: Option<Option<i64>>`.
  - Tier: `quality_tiers::HI_RES_192` (`hi_res_192`) distingue a faixa de 24 bits e 176,4 kHz ou mais. Entra nos enums de `status.quality_tier` e `track.started.quality_tier`.
  - Catálogo: `CatalogItem.quality_tier?` (`lossy`, `lossless`, `hi_res`), derivado de `quality` no core.
  - Detalhe da faixa: `TrackDetail.artist_id?`, `album_id?`, `artists?` (`[{ "id", "name" }]`, tipo `TrackArtist`, na ordem da API) e `qualities?`. Fixture `responses/track.detail.json` com dois artistas e `album_id`.
  - Tocar embaralhado: `PlayParams.shuffle?: bool`. Com `true`, o core embaralha `tracks` com seed nova, sem pivô, começa na primeira da ordem embaralhada e ignora `index`. Fixture `requests/play.shuffle.json`.
  - Tag `v1.17.0` só o dono cria. Spec em `docs/specs/2026-11-08-v1-17-player-links-shuffle-quality.md`.

- Protocolo v1.16 (`PROTOCOL_MINOR` = 16, crate 0.14.0), aditivo.
  - Mute: método `mute.set` (`MuteSetParams { muted: bool }`), resposta `StatusSnapshot`, campos `status.muted?` e `playback.state.muted?`.
  - Qualidade: `status.quality_requested?` com a preferência do usuário (`LOW`, `HIGH`, `LOSSLESS`, `HI_RES_LOSSLESS`); `hello.qualities?` com `[{ "id": "LOW", "tier": "lossy" }, ...]`.
  - Parse de qualidade: reversão de `b62fc15`; `MQA` e outros aliases não padronizados são rejeitados no contrato.
  - Play com índice: `PlayParams.index?` para início direto na faixa N; validação de intervalo (`invalid_request` fora do limite).
  - Trava de volume: `status.volume_locked?` e `status.volume_lock_reason?` (`exclusive`, `forced`).
  - Volume no evento: `playback.state.volume?`.
  - Repeat no handshake: `hello.repeat_modes?` (`["Off", "All", "One"]`).
  - Tag `v1.16.0` só o dono cria. Spec em `docs/specs/2026-11-08-v1-16-player-gaps.md`.

- Protocolo v1.15 (`PROTOCOL_MINOR` = 15, crate 0.13.0), aditivo. `catalog.home`
  ganha `feed?` (`for_you` quando ausente, `editorial`, `uploads`), código
  extensível: valor desconhecido é preservado no parse e o core responde
  `invalid_request`, sem normalizar para o padrão. O servidor anuncia sempre
  `catalog.feeds`. Entram `section_layouts::COMPACT` (`compact`) e
  `section_kinds::RECENTLY_PLAYED` (`recently_played`). Campo novo no schema em
  `$defs/catalogHomeParams.properties.feed`, sem enum fechado. Fixture
  `responses/catalog.home.editorial.json` fictício com seção `recently_played`
  em `compact`; `requests/catalog.home.json` passa a mandar `feed: "for_you"`.
  Nenhum método, enum fechado ou `PlaySource` novo. Docs em
  `docs/methods.md`, `docs/route.md`, `docs/status.md` e `docs/versioning.md`.
  Tag `v1.15.0` só o dono cria.

- Protocolo v1.14 (`PROTOCOL_MINOR` = 14, crate 0.12.0), aditivo. `AuthState`
  ganha `profile?` (`UserProfile` tudo opcional: `username?`,
  `first_name?`, `last_name?`, `display_name?`, `email?`,
  `email_verified?`, `artist_id?`); o fluxo de auth não muda. Schema ganha
  `$defs/userProfile` (`string|null` por campo, sem `minLength`
  restritivo) e `authState.properties.profile`. Fixtures fictícios
  (`ouvinte42` / `Ouvinte Silva`, email `ouvinte42@example.invalid`) em
  `responses/auth.status.json`, `responses/auth.complete.json` e
  `events/auth.changed.logged_in.json`; `FakeDaemon` devolve profile
  completo logado e ausente deslogado. Roundtrip cobre ausente, parcial
  (só `username`) e completo; legado sem `profile` parseia com
  `profile: None`. Cliente só lê `profile` com
  `hello.protocol.minor >= 14`. Docs atualizados em `docs/methods.md`,
  `docs/versioning.md`, `docs/status.md` e `docs/README.md`. Spec em
  `docs/specs/2026-11-06-auth-user-profile.md`. Tag `v1.14.0` só o dono
  cria.

### Added

- Protocolo v1.13 (`PROTOCOL_MINOR` = 13, crate 0.11.0), aditivo. Método
  `repeat.set { mode }` com `mode` em `Off`, `All` ou `One`, resultado vazio e
  eco em `status.repeat` e `playback.state.repeat?`; `mode` desconhecido
  responde `invalid_request` sem alterar o estado. Resultado de `track` tipado
  como `TrackDetail` (`id` mais `title?`, `artist?`, `album?`, `image_id?`,
  `duration_ms?`, `images?`); o fixture 1.12 (`id` + `title`) continua válido
  porque o schema aceita campo adicional. `track.started` ganha metadados
  opcionais (`title?`, `artist?`, `album?`, `image_id?`, `duration_ms?`), sem
  `images` no evento. `StatusSnapshot` e `track.started` ganham `output?` (só o
  formato negociado), `converted?` e `fallback?` (`requested_mode`, `mode`,
  `code`, sem `message`); os campos achatados de formato continuam sendo a
  fonte decodificada. `queue.shuffle` ganha `scope?` (`kind` em `tracks`,
  `favorites`, `albums`, `artists` ou `playlists`, com `seed?` do sorteio);
  sem `scope` o método é o da v1.10/v1.11. `FakeDaemon` resolve um item fixo
  por `kind` e devolve `source`. Docs atualizados em `docs/methods.md`,
  `docs/route.md`, `docs/status.md` e `docs/versioning.md`. Spec na unificada
  da barra do player (perguntas 2, 3 e 7 ao dono; regra do `previous` de 3 s e
  efeitos no player ficam no core, fora deste repo).

### Added

- Payloads tipados para params de `play` (`PlayParams`), `seek` (`SeekParams`),
  `queue.set` (`QueueSetParams`), `volume.set` (`VolumeSetParams`),
  `quality.set` (`QualitySetParams`), `device.select` (`DeviceSelectParams`) e
  `exclusive.set` (`ExclusiveSetParams`), com round-trip de fixture em
  `tests/params_roundtrip.rs`. Aditivo: nenhum campo de wire novo e
  `PROTOCOL_MINOR` continua 12. Spec em
  `docs/specs/2026-11-04-params-and-seq.md`.

### Fixed

- `event.seq` documentado explicitamente como contínuo ao filtrar família:
  evento filtrado não avança o contador, batendo com o sidecar de áudio. O
  `quality_tier` passa a descrever a regra do core (`served_tier` vence,
  formato como fallback). Decisão registrada: `search` sem `seed` usa
  `seed = 0` no engine; `seed` opcional aditiva fica recomendada para a
  próxima minor. Nos três casos o wire não muda.
- Semântica do volume forçado corrigida na documentação antes de qualquer
  release: `force: true` trava a saída em 100% e passa o controle ao
  sistema/dispositivo, em vez de abrir mão do bit-perfect. O wire não muda.
- Schema v1 passa a cobrir `quality.set`, a recusar método sem ramo declarado e
  a provar a paridade com `methods::ALL`. O fixture de `volume.set` volta a
  documentar sucesso, como `docs/methods.md` e o `FakeDaemon` já faziam.

### Added

- Protocolo v1.12 (`PROTOCOL_MINOR` = 12, crate 0.10.0), aditivo. Método
  `quality.set { quality }` recarrega a faixa atual na nova qualidade e na
  mesma posição, com `HI_RES` aceito como alias de `HI_RES_LOSSLESS`; valor
  desconhecido responde `invalid_request`. O resultado é vazio e a troca sai
  em `track.started`/`playback.state`. Spec em
  `docs/specs/2026-11-02-quality-set.md`.
- Planejado (sem implementação): `queue.shuffle` com `scope` opcional
  (`tracks`, `favorites`, `albums`, `artists`, `playlists`) e `seed` do
  sorteio; o engine resolve o item, monta a fila e devolve `source` (v1.12
  aditiva). Spec em `docs/specs/2026-11-02-queue-shuffle-scope.md`.

## [1.11.0] - 2026-11-02

### Added

- Payload `QueueSource` (`kind`, `title`, `item_type?`, `item_id?`) e módulo
  `queue_source_kinds`; `quality_tiers` com `lossy`, `lossless` e `hi_res`.
- `play` e `queue.set` aceitam `source` opcional; `queue.get`, `queue.shuffle`
  e `queue.unshuffle` devolvem `source` quando a fila tem origem.
- `playback.state` e `StatusSnapshot` ganham `source` opcional.
- `StatusSnapshot` e `TrackStarted` ganham `quality_tier` e `quality_label`
  opcionais, derivados no core do formato negociado.
- `volume.set` aceita `force` (default `false`); `StatusSnapshot` devolve
  `volume_forced`.
- Fixtures de request/response/event para source, qualidade e volume com
  force; schema `queueSource` e campos novos nas definições afetadas.
- Spec `docs/specs/2026-11-02-playback-source-quality.md`.
- `FakeDaemon` guarda e ecoa `source`, responde `volume.set` com `force` e
  devolve `volume_forced` no `status`.

### Changed

- Crate `0.9.0`; `PROTOCOL_MINOR` = 11.
- Cobertura: 38 métodos e 12 eventos; 69 definições e 137 fixtures.
- `docs/methods.md` descreve `source`, tier de qualidade e `force`; a nota de
  `volume.set` não suportado no engine foi corrigida.

### Fixed

- Marcadores de conflito não resolvidos em `docs/status.md` herdados do merge
  da integração 2026-11-01.

## [1.10.0] - 2026-11-01

### Added

- Métodos `queue.shuffle { seed?, pivot? }` e `queue.unshuffle {}`, com
  resultado `{ tracks, index, seed, shuffled }`, fixtures de request e
  response.
- Payloads `QueueShuffleParams`, `QueueSnapshot`, `QueueShuffleResult` e
  `QueueUnshuffleResult`.
- Spec `docs/specs/2026-11-01-queue-shuffle.md`.

### Changed

- Crate `0.8.0`; `PROTOCOL_MINOR` = 10.
- `queueSnapshot` no schema aceita `seed` e `shuffled` opcionais; `queue.get`
  e `queue.set` continuam compatíveis.
- Cobertura: 38 métodos e 12 eventos; 68 definições e 130 fixtures.
- `docs/methods.md`, `docs/versioning.md` e `docs/status.md` descrevem o
  shuffle com seed e pivot.

### Fixed

- Nada.

## [1.9.0] - 2026-11-01

### Added

- `search` aceita `scope` (`catalog` ou `library`), `types`, `sort`,
  `reverse` e `filters` opcionais, mantendo `query` e `limit`.
- Payloads `SearchParams` e `SearchFilters`; módulos `search_scopes`,
  `search_types`, `search_sorts` e `search_limits`.
- Fixtures de request e response para busca de catálogo e de biblioteca.
- Spec `docs/specs/2026-11-01-search-scope-filters.md`.

### Changed

- Crate `0.7.0`; `PROTOCOL_MINOR` = 9.
- `searchResults` no schema descreve `top`, `tracks`, `albums`, `artists`,
  `playlists` e `total_*`; `query`, `total` e `sections` continuam opcionais
  para os fixtures v1.6.
- `docs/methods.md`, `docs/status.md` e `docs/versioning.md` descrevem escopo,
  filtros e degradação do catálogo.

### Fixed

- Nada.

## [1.8.0] - 2026-11-01

### Added

- Método `library.query` com params `kind`, `limit`, `offset` e `sort`, e
  resultado `items` (`CatalogItem`) mais `total`, com fixtures de request e
  response.
- Payloads `LibraryQueryParams` e `LibraryQueryResult`; módulos
  `library_limits`, `library_kinds` e `library_sorts`.
- `playback.state` aceita `position_ms` e `duration_ms` opcionais.
- `FakeDaemon` responde `library.query` com paginação e recusa `kind`
  desconhecido.
- Spec `docs/specs/2026-11-01-library-query.md`.

### Changed

- Crate `0.6.0`; `PROTOCOL_MINOR` = 8.
- Cobertura: 36 métodos e 12 eventos.
- Fixture de response de `previous` passa a documentar sucesso.
- `docs/methods.md`, `docs/versioning.md` e `docs/status.md` descrevem a
  listagem da biblioteca e o estado de playback com posição.

## [1.7.0] - 2026-11-01

### Added

- Capability `auth.external` no hello.
- `auth.login` aceita `flow: "external"`: `AuthChallenge` com `user_code: ""`,
  `verification_uri` igual à URL de autorização PKCE S256, `interval: 0` e
  `expires_in: 300`.
- Método `auth.complete { login_id, callback_url }`, com resposta `AuthState` e
  fixtures de request e response.
- Payload `AuthCompleteParams`; módulo `auth_flows` ganha `EXTERNAL`.
- `FakeDaemon` com login external, conclusão, `code` repetido, `login_id`
  desconhecido, callback vazio e negado.
- Fixtures de compatibilidade v1.6 em `fixtures/compat/v1_6/`.
- `docs/specs/2026-11-01-auth-external.md`, com fluxo, segurança, diferença
  device × external, responsabilidades por cliente e decisões em aberto.

### Changed

- Crate `0.5.0`; `PROTOCOL_MINOR` = 7.
- Cobertura: 35 métodos e 12 eventos.
- `schema/v1/message.schema.json`: `authChallenge.user_code` passa a aceitar
  string vazia (só o external usa); `authCompleteParams` exige `login_id` e
  `callback_url`.
- `docs/methods.md`, `docs/versioning.md` e `docs/status.md` descrevem o login
  externo.

### Deprecated

- Nada. Device continua válido para catálogo e TV.

## [1.6.0] - 2026-10-31

### Added

- Métodos aditivos `catalog.home`, `catalog.artist`, `catalog.album`,
  `catalog.playlist` e `catalog.more`, com fixtures de request e response.
- Capabilities `catalog.browse` e `catalog.guest` no hello; `catalog.guest`
  declara que catálogo e busca funcionam sem sessão.
- Payloads `CatalogPage`, `CatalogSection`, `CatalogItem`, `ImageTemplate` e
  params dos cinco métodos; módulos `catalog_limits`, `item_types`,
  `section_kinds`, `section_layouts` e `audiences`.
- `search` aceita o campo opcional `sections` no resultado.
- Imagem por `image_id` opaco e `ImageTemplate`; o schema recusa template com
  query, fragmento ou usuário e `image_id` com URL.
- `FakeDaemon` com os cinco métodos de catálogo, home `guest` e `user`, seção
  pessoal sinalizada, `unauthorized` em playlist pessoal e cursor.
- Fixtures de erro de catálogo (`unauthorized`, cursor inválido, `rate_limited`)
  e de compatibilidade v1.5 em `fixtures/compat/v1_5/`.
- `docs/specs/2026-10-31-catalog-browse.md`, com evidências, paridade IPC/FFI,
  decisões em aberto e o que core, engine e app implementam.

### Changed

- Crate `0.4.0`; `PROTOCOL_MINOR` = 6.
- Cobertura: 34 métodos e 12 eventos.
- `docs/methods.md`, `docs/versioning.md`, `docs/errors.md` e `docs/status.md`
  descrevem o catálogo.

## [1.5.0] - 2026-10-31

### Added

- Métodos aditivos `auth.login` (device flow, `flow` opcional) e `auth.logout`,
  com fixtures de request e response.
- Evento `auth.changed` (`pending`, `logged_in`, `logged_out`, `failed`), com
  fixtures por estado.
- Capabilities `auth` e `auth.device` no hello.
- `AuthState.pending` opcional.
- Payloads `AuthChallenge`, `AuthChanged` e `AuthLoginParams`; módulos
  `auth_flows`, `auth_states` e `auth_failures`.
- `FakeDaemon` com `auth.status`, `auth.login`, `auth.logout`,
  `complete_login` e `fail_login`.
- Fixtures de compatibilidade v1.4 em `fixtures/compat/v1_4/`.
- `docs/specs/2026-10-31-auth-device-flow.md`.

### Changed

- `docs/architecture.md`, `transport-ipc.md` e `transport-ffi.md`: macOS usa FFI
  com o core embutido; Unix socket vale só para Linux.
- Crate `0.3.0`; `PROTOCOL_MINOR` = 5.
- Cobertura: 29 métodos e 12 eventos.

## [1.4.0] - 2026-10-31

### Added

- `response.method` opcional: o servidor ecoa o método e o cliente continua
  correlacionando por `id`; response sem `method` segue válida.
- `event.seq` e `status.seq` opcionais, monotônicos por conexão e sem semântica
  de lacuna.
- Métodos aditivos `volume.set` e `previous`, com fixtures. O engine ainda
  responde `unsupported_method` até implementar.
- Fixtures de request e response para os 27 métodos em `fixtures/requests/` e
  `fixtures/responses/`.
- Fixtures dos 11 eventos em `fixtures/events/`, com `seq`.
- Fixtures de compatibilidade v1.0, v1.1, v1.2 e v1.3 em `fixtures/compat/`.
- Schema valida `params` por método e `result` por `method`; `method` ausente
  em response continua válido.
- `FakeDaemon` em `src/fake.rs` e feature `fake`, com testes de integração.
- Teste de cobertura de métodos, eventos e roundtrip de toda a árvore de
  fixtures.
- `docs/adr/0002-ffi-type-ownership.md`: `talune-ffi` é dono dos DTOs e do
  UniFFI; o protocolo é dono do wire e dos fixtures.
- Crate `0.2.0`.

### Changed

- `Quality::Unknown` ordena abaixo dos degraus conhecidos, não sobe o teto e
  não é selecionado automaticamente; `min` ignora desconhecido e `highest`
  escolhe só degrau conhecido.
- Cobertura de testes: 7 unitários, 35 de contrato, 4 de cobertura e 7 de fake.

### Fixed

- `Quality` e `DenialReason` aceitam códigos desconhecidos no wire.
- Schema exige `status` em `playback.state`.
- `response` com `result: null` não é mais tratada como resposta sem resultado.
- CI valida fixtures de subdiretórios e roda a feature `fake`.

## [1.3.0] - 2026-10-30

### Added

- Campo opcional `buffering` em `playback.state` e no snapshot de `status`,
  com fixture própria. Não existe evento `playback.buffering`.

## [1.2.0] - 2026-10-30

### Added

- Método `auth.status` e evento `playback.denied`, com defs de schema e
  fixtures.
- `payloads::Quality` com ordem, `as_str`, `parse` e `min`, cobrindo `LOW`,
  `HIGH`, `LOSSLESS` e `HI_RES_LOSSLESS` (aceita alias `HI_RES`).
- `payloads::DenialReason`, `payloads::PlaybackDenial` e `payloads::AuthState`.

## [1.1.0] - 2026-10-29

### Added

- Constantes e documentação de `exclusive.set`, `cache.stats`, `cache.prune` e
  `cache.clear`.
- Parâmetros de `play`: `autoplay`, `exclusive`, `start_seconds` e
  `max_seconds`.
- Payloads tipados no módulo `payloads`, com `Event::with_payload` e
  `Event::payload`.
- Constantes `playback_states`, `output_modes` e `repeat_modes`.
- Eventos `output.fallback`, `device.lost` e `device.recovered`.
- Códigos de erro `device_disconnected`, `device_busy`, `device_not_found`,
  `format_unsupported` e `decode_failed`.
- Campos opcionais `device_id` e `mode` em `track.started`; `device_id`, `mode`
  e `fallback_reason` em `status`.
- Fixtures de `track.started`, `output.fallback`, `device.lost`,
  `device.recovered` e resposta de erro de device.

## [0.1.0] - 2026-10-27

### Added

- Envelope, schema, fixtures e testes de contrato.
