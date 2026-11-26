# Métodos e eventos

## Handshake

| Tipo | Direção | Campos |
| --- | --- | --- |
| `hello` | servidor para cliente | `protocol`, `server`, `capabilities`, `qualities?` (v1.16), `repeat_modes?` (v1.16) |
| `hello` | cliente para servidor | `protocol`, `client` |

## Comandos

| Método | Params | Resultado |
| --- | --- | --- |
| `ping` | — | `pong` |
| `status` | — | snapshot do player; `device_id`, `mode` e `fallback_reason` opcionais (v1.1), `buffering` opcional (v1.3), `seq` opcional (v1.4), `source`, `quality_tier`, `quality_label` e `volume_forced` opcionais (v1.11), `repeat` maiúsculo (`Off`, `All`, `One`, v1.13), `output?`, `converted?` e `fallback?` (v1.13), `muted?`, `quality_requested?`, `volume_locked?`, `volume_lock_reason?` (v1.16) |
| `search` | `query`, `limit`, `scope`, `types`, `sort`, `reverse`, `filters` (v1.9) | `SearchResults` |
| `suggest` | `query`, `limit` | sugestões |
| `track` | `id` | `TrackDetail` (v1.13: `id` mais `title?`, `artist?`, `album?`, `image_id?`, `duration_ms?`, `images?`) |
| `lyrics` | `track_id` | texto e sincronizada |
| `play` | `tracks`, `index` opcional (v1.16), `quality`, `device`, `autoplay`, `exclusive`, `start_seconds`, `max_seconds`, `source` opcional (v1.11), `shuffle` opcional (v1.17), `scope` opcional (v1.24; `tracks` vazio é válido com `scope`) | ok |
| `pause`, `resume`, `stop` | — | ok |
| `seek` | `seconds` | ok |
| `next`, `previous` | — | ok |
| `queue.get`, `queue.set` | fila; `source` opcional no `queue.set` (v1.11), ecoado no `queue.get` | fila |
| `queue.shuffle` | `seed`, `pivot`, ambos opcionais (v1.10); `scope?` com `kind` (`tracks`, `favorites`, `albums`, `artists`, `playlists`), `seed?` (v1.13) e `container?` (v1.24, só em `albums`, `artists` e `playlists`); a origem da fila é preservada (v1.11) | ordem, índice 0, `seed`, `shuffled: true` e `source` (v1.11; obrigatório com `scope`) |
| `queue.unshuffle` | — | ordem original, índice 0, `seed: null`, `shuffled: false` (v1.10) e `source` (v1.11) |
| `devices.list` | — | dispositivos |
| `device.select` | `device` | ok |
| `exclusive.set` | `enabled` | ok |
| `volume.set` | `volume` de 0 a 1; `force` opcional (v1.11) | ok |
| `mute.set` | `muted` (bool, v1.16) | snapshot de `status` |
| `repeat.set` | `mode` (`Off`, `All` ou `One`, v1.13) | ok; `playback.state` com `repeat` |
| `quality.set` | `quality` (`LOW`, `HIGH`, `LOSSLESS`, `HI_RES_LOSSLESS`; `HI_RES` é alias, v1.12) | ok |
| `cache.stats` | `scope?` (`audio` padrão, `covers`, v1.19) | arquivos, bytes e idades; com `covers`, `max_bytes` é o orçamento e `oldest`/`newest` são segundos Unix |
| `cache.prune` | `scope?` (v1.19) | removidos e bytes liberados |
| `cache.clear` | `scope?` (v1.19) | arquivos removidos |
| `library.stats` | — | contagens |
| `library.sync` | `mode` | estatísticas |
| `library.query` | `kind`, `limit`, `offset`, `sort`, `downloaded?` (v1.19) | `items` e `total` (v1.8) |
| `library.recents` | `day_limit?`, `entry_limit?` (1–100; padrões 7 e 50, v1.19) | `days` com entradas por origem (v1.19) |
| `library.recentsRemove` | `kind`, `item_id` (v1.19) | `{ removed }` (v1.19) |
| `library.history` | `limit?` (1–100, padrão 50), `cursor?` (v1.20) | `{ items, next_cursor? }`, uma linha por execução (v1.20) |
| `library.recentAlbums` | `limit?` (1–100, padrão 50), `offset?` (v1.20) | `{ items, total }` com `album`, `album_saved`, `added_at` e `tracks?` (v1.20) |
| `library.save`, `library.remove` | `kind`, `id` (v1.19) | `{ kind, id, saved }` (v1.19) |
| `auth.status` | — | `logged_in`, `tier`, `expires_at`, `country` (v1.2); `pending` opcional (v1.5); `profile` opcional (v1.14) |
| `auth.login` | `flow` opcional, default `device`; `external` desde v1.7 | `login_id`, `flow`, `user_code`, `verification_uri`, `verification_uri_complete` opcional, `expires_in`, `interval` (v1.5) |
| `auth.complete` | `login_id`, `callback_url` | `AuthState` (v1.7), com `profile` opcional (v1.14) |
| `auth.logout` | — | ok (v1.5) |
| `settings.get`, `settings.set` | chave/valor | settings |
| `catalog.home` | `feed`, `limit`, `country`, `locale`, `seed`, todos opcionais | `CatalogPage` sem `item` (v1.6); `feed?` desde v1.15 (`for_you` padrão, `editorial`, `uploads`) |
| `catalog.artist`, `catalog.album`, `catalog.playlist` | `id`, `limit`, `country`, `locale` | `CatalogPage` com `item` (v1.6) |
| `catalog.more` | `cursor`, `limit` | `CatalogPage` com uma seção (v1.6) |
| `catalog.explore` | `limit?`, `country?`, `locale?`, `seed?` (v1.19) | `CatalogPage` normalizada de Explorar (v1.19) |
| `catalog.video` | `id`, `limit?`, `country?`, `locale?` (v1.19) | `CatalogPage` com `item` de vídeo e seção `similar_videos` (v1.19) |
| `catalog.albumCredits` | `id` (v1.19) | `{ review?, roles, tracks }` (v1.19) |
| `collection.saveLater` | `limit?`, `cursor?` (v1.19) | `{ items, next_cursor? }` (v1.19) |
| `collection.saveLaterAdd`, `collection.saveLaterRemove` | `kind`, `id` (v1.19) | `{ kind, id, saved }` (v1.19) |
| `collection.purchases` | — (v1.19) | `{ albums, tracks, unreadable }` (v1.19) |
| `collection.mixes` | `limit?`, `cursor?` (v1.21) | `CatalogPage` com seções `mix_list` (v1.21) |
| `collection.feed` | `limit?` (v1.22) | `{ entries, unseen_total }` com atividades de lançamento e mix (v1.22) |
| `scrobble.status` | — (v1.19) | `{ connected, username?, pending?, enabled? }` (v1.25) |
| `scrobble.login` | — (v1.19) | `{ login_id, verification_uri, expires_in }` (v1.19; v1.25 usa fluxo desktop `auth.getToken`) |
| `scrobble.complete` | `login_id` (v1.19) | `{ connected, username?, pending?, enabled? }` (v1.25) |
| `scrobble.logout` | — (v1.19) | ok |
| `image.get` | `image_id`, `size?` | `{ mime, data_base64 }` (v1.18; capability `images`; desde v1.19 `size` é validado pela escada e ignorado, sempre 1280) |
| `video.get` | `video_id` | `{ mime: "video/mp4", data_base64 }` (v1.18; capability `videos`; desde v1.19 sempre o maior tamanho da escada) |

`volume.set` e `previous` entraram no wire na v1.4. `previous` foi implementado
no engine Windows, hoje arquivado, na v1.8: volta uma faixa na fila e reinicia a
faixa atual quando já está no primeiro item. `volume.set` foi implementado no
mesmo engine e aplica o volume no player compartilhado. Desde a v1.11 o params
aceita `force` (default `false`): com `force: true` a saída fica travada em
volume 1.0 em qualquer modo, o volume do TALUNE fica indisponível e o controle
passa ao volume do sistema/dispositivo; sem `force`, o player aplica o volume
de software e o modo exclusivo segue em 1.0 por bit-perfect. O snapshot de
`status` devolve `volume_forced` com o estado do toggle.

`auth.login` e `auth.logout` entraram no wire na v1.5, com o device flow
definido em [specs/2026-10-31-auth-device-flow.md](specs/2026-10-31-auth-device-flow.md).
O servidor anuncia as capabilities `auth` e `auth.device`. Servidor v1.4 ou
anterior responde `unsupported_method`; o cliente trata como engine
desatualizado.

O resultado de `auth.login` nunca carrega `device_code`, token ou URL assinada.
`verification_uri` e `user_code` são públicos pelo RFC 8628. O core faz o
polling e o cliente apenas abre a URL ou mostra o código. `auth.login` com login
pendente e não expirado devolve o mesmo desafio. `auth.logout` é idempotente e
cancela login pendente. `flow` sem capability correspondente devolve
`unsupported_capability`.

`auth.external` e `auth.complete` entraram no wire na v1.7, com o contrato
definido em
[specs/2026-11-01-auth-external.md](specs/2026-11-01-auth-external.md). O
servidor anuncia `auth.external`. `auth.login` com `flow: "external"` devolve
`user_code: ""`, `interval: 0`, `expires_in: 300` e `verification_uri` igual à
URL de autorização PKCE (S256) real. O cliente abre essa URL, o usuário autoriza
e o cliente devolve a URL final do navegador em `auth.complete`. O core valida
`state`, troca o `code` e emite `auth.changed`. O `callback_url` contém um
`code` de uso único: não vai para log nem para disco. Device continua válido
para catálogo e TV; servidor v1.6 ou anterior responde `unsupported_method` em
`auth.complete` e não anuncia `auth.external`.

`library.query` entrou no wire na v1.8, com o contrato definido em
[specs/2026-11-01-library-query.md](specs/2026-11-01-library-query.md). A
capability continua sendo `library`. Params: `kind` (`albums`, `artists`,
`tracks`, `playlists` ou `favorites`), `limit` de 1 a 100 (default 50),
`offset` (default 0) e `sort` (`added`, `alphabetical`, `release` ou `artist`;
desconhecido degrada para `added`). Resultado: `items` com `CatalogItem` e
`total` antes da paginação. O `type` do item é o singular do `kind`;
`favorites` devolve faixas. Consulta vazia devolve lista vazia e `total` 0.
`kind` desconhecido ou `limit` fora de 1..100 devolve `invalid_request`.

`library.recents` e `library.recentsRemove` entram na v1.19. A entrada carrega
`kind`, `title`, `subtitle?`, `item_type?`, `item_id?`, `owner?`, `image_id?`,
`play_count` e `last_played_at`. `image_id` é identificador de capa resolvido
por `image.get`, nunca URL. O core só agrega origens com identidade estável
(`album`, `artist` e `playlist`); `search`, `library` ("Músicas"), `section`,
`unknown`, `mix`, `radio` e `video` ficam no histórico bruto e fora da resposta.
A remoção apaga a linha do agregado e devolve `{ removed }`; `kind` ou `item_id`
vazio responde `invalid_request`. O evento `library.recentsChanged {}` não tem
payload e pede ao cliente refazer a leitura. Capability `library`.

`library.history` e `library.recentAlbums` entram na v1.20
([specs/2026-11-09-v1-20.md](specs/2026-11-09-v1-20.md)). O histórico devolve
uma linha por execução elegível (completa ou com 30 s ouvidos), mais nova
primeiro, com `play_id`, `track_id`, `title?`, `artist?`, `album?`,
`album_id?`, `image_id?`, `duration_ms?` e `played_at`; o `next_cursor` é
opaco. `library.recentAlbums` junta álbum salvo e faixa curtida numa lista
única, ordenada pela adição mais recente; `album_saved: false` traz as faixas
curtidas em `tracks`, `album_saved: true` omite `tracks` e o cliente abre o
disco por `catalog.album`. Limite fora de 1..100 ou cursor inválido responde
`invalid_request`. O evento `library.historyChanged {}` pede ao cliente refazer
`library.history`. Capability `library`.

`search` ganhou escopo, tipos, ordenação e filtros na v1.9, com o contrato em
[specs/2026-11-01-search-scope-filters.md](specs/2026-11-01-search-scope-filters.md).
`scope` escolhe `catalog` (default) ou `library`; `types` restringe `tracks`,
`albums`, `artists` e `playlists`; `sort` aceita `relevance`, `added`,
`updated`, `alphabetical`, `release`, `artist`, `label`, `random` e `listen`;
`reverse` inverte a ordem; `filters` aceita `favorites`, `downloaded`, `hires`,
`label`, `artist_id` e `genre`. `limit` continua de 1 a 100, com default 5.
`query` vazia, `limit` fora da faixa, `scope` e `sort` desconhecidos devolvem
`invalid_request`. No catálogo, filtros de biblioteca e `reverse` são ignorados
e `sort` diferente de `relevance` degrada para `relevance`. Na biblioteca,
`genre` é ignorado porque não existe coluna; `favorites` é aceito e não
restringe. A resposta continua `SearchResults` do core: `tracks`, `albums`,
`artists`, `playlists`, `top` e `total_*`, sem campo novo.

`queue.shuffle` e `queue.unshuffle` entraram no wire na v1.10, com o contrato
em [specs/2026-11-01-queue-shuffle.md](specs/2026-11-01-queue-shuffle.md).
`queue.shuffle` aceita `seed` u32 e `pivot` i64 opcionais. Sem `seed`, o engine
gera um u32 e devolve em `result.seed`. `pivot: null` explícito (v1.17) pede ordem sem âncora: a primeira faixa varia com a seed.
Sem `pivot`, usa a faixa atual do
player; sem faixa atual, a primeira da fila. O pivot fica em primeiro e o
índice devolvido é 0. A mesma seed, a mesma fila e o mesmo pivot devolvem a
mesma ordem, porque o engine sempre parte da fila original guardada no daemon.
Pivot desconhecido cai na primeira faixa. Fila vazia devolve `tracks: []` e
`index: 0`, sem erro.

`queue.unshuffle` devolve a ordem original com índice 0, `seed: null` e
`shuffled: false`. `queue.get` continua com `tracks` e `index`; `seed` e
`shuffled` são opcionais desde a v1.10 e ficam ausentes em engine antigo.
Na v1.24 o snapshot ganha `scope?` (o escopo que montou a fila, ausente sem
escopo) e `play` aceita `scope?` com `tracks` vazio: monta a fila a partir da
base do escopo, `container?` fixa o item (`albums`, `artists` e `playlists`;
nos demais responde `invalid_request`) e item fora da base responde
`not_found`.
Depois da v1.10 a UI não gera ordem local: o botão de aleatório chama o
engine e o estado vem de `queue.get`. Servidor v1.9 ou anterior responde
`unsupported_method` nos dois métodos novos. Cliente v1.9 com servidor v1.10
mantém o shuffle local até ler `hello.protocol.minor` 10.

`repeat.set`, `TrackDetail`, metadados em `track.started`, `output` plano,
`fallback` estruturado e `scope` em `queue.shuffle` entram na v1.13, definidos
na spec unificada da barra do player (v1.13, `docs/specs/2026-11-05-v1-13-barra-player-unificada.md`).
`repeat.set { mode }` aceita só `Off`, `All` ou `One`; idempotente, fila vazia
aceita e ecoa; `mode` ausente, de outro tipo ou desconhecido responde
`invalid_request` sem alterar o estado. O eco sai em `status.repeat` (que passa
ao maiúsculo do fio: `Off`, `All`, `One`; o schema aceita os dois, sem quebra)
e em `playback.state.repeat?`. O cliente nunca envia código desconhecido e
desenha ícone neutro ao receber um. O resultado de `track` é `TrackDetail`:
`id` igual ao 1.12 mais opcionais `title`, `artist`, `album`, `image_id`
(opaco, nunca URL; vazio ou com `://` é descartado), `duration_ms` e `images`
(molde `{id}`/`{size}`, sem query assinada). Engine 1.13 não reemite chave fora
da tabela. `track.started` carrega os mesmos opcionais menos `images`, mais
`output?`/`converted?`/`fallback?`. Os campos achatados de formato no snapshot
e em `track.started` são a fonte decodificada; `output?` carrega só o formato
negociado (quatro inteiros); `converted?` é ausente sem `output` ou sem formato
conhecido, `false` quando fonte e saída são iguais, `true` quando algum difere;
`fallback?` tem `requested_mode`, `mode` e `code`
(`device_busy`, `format_unsupported`, `device_not_found`), sem `message`
(a mensagem segue só no evento `output.fallback`). `bit_perfect` significa
exclusivo mais formato negociado igual ao decodificado nos quatro campos;
shared é sempre falso. `queue.shuffle` com `scope` resolve o item no engine,
monta a fila e devolve `source` obrigatório; `kind` desconhecido responde
`invalid_request`. Cliente só envia `repeat.set` e `scope` com
`hello.protocol.minor >= 13`. Fora desta minor: favorito, letra normalizada,
settings reais, mute e trava de volume explicada.

`play`, `queue.set`, `queue.get`, `queue.shuffle`, `queue.unshuffle`,
`playback.state` e `status` ganham `source` opcional na v1.11, definido em
[specs/2026-11-02-playback-source-quality.md](specs/2026-11-02-playback-source-quality.md).
`source` é a origem da fila: `kind` (`library`, `search`, `album`, `artist`,
`playlist` ou `section`), `title` e, quando a origem é um item de catálogo,
`item_type` e `item_id`. O cliente envia no `queue.set`/`play` que cria a
fila; o engine guarda, ecoa no `queue.get` e nos resultados de shuffle
(a origem não muda com a ordem) e devolve no `playback.state` e no snapshot de
`status`. Sem `source` no `queue.set`, a origem anterior é limpa. Servidor
v1.10 ou anterior ignora o campo; cliente v1.10 mantém inferência local.

`status` e `track.started` ganham `quality_tier` e `quality_label` opcionais
na v1.11: o tier (`lossy`, `lossless` ou `hi_res`) é o `resolved_tier` do core
— o código de qualidade servido (pós-ladder) mapeado por `served_tier` tem
prioridade; sem tier servido, a derivação pelo formato negociado e pela
qualidade pedida decide (`LOW` → `lossy`; bits válidos acima de 16 ou taxa
acima de 48 kHz → `hi_res`; formato não vazio → `lossless`) — e o rótulo
(`16-BIT 44.1KHZ`) continua derivado só do formato. Na v1.17 o tier `hi_res_192` separa 24 bits com 176,4 kHz ou mais do `hi_res`; e
`lossy` ganha rótulo `AAC 320 kbps` (HIGH) ou `AAC 96 kbps` (LOW) em
`quality_label`. Uma implementação para o
cliente único nos cinco alvos. Campo ausente significa qualidade servida
desconhecida e sem formato negociado; cliente v1.10 deriva local como hoje.
Regra em [specs/2026-11-04-params-and-seq.md](specs/2026-11-04-params-and-seq.md).

Os cinco métodos `catalog.*` entraram no wire na v1.6, com o contrato definido em
[specs/2026-10-31-catalog-browse.md](specs/2026-10-31-catalog-browse.md). O
servidor anuncia `catalog.browse` e, quando funcionam sem sessão,
`catalog.guest`. Servidor v1.5 ou anterior responde `unsupported_method`; o
cliente trata como engine desatualizado e mantém a tela anterior.

O resultado é sempre `CatalogPage`: seções ordenadas (`CatalogSection`) com itens
polimórficos por `type` (`CatalogItem`). `search` ganha o campo opcional
`sections` com o mesmo tipo. O `id` de item `track` é o inteiro decimal aceito
por `play`. Imagem é `image_id` opaco mais o `ImageTemplate` da página; nunca URL
pronta, token ou URL assinada. Seção que exige sessão chega com
`requires_session` e `items` vazio; método ou cursor pessoal sem sessão devolve
`unauthorized`. `catalog.more` continua uma seção por `next_cursor` opaco.

Na v1.15 `catalog.home` ganha `feed?` e o servidor anuncia sempre
`catalog.feeds`. `feed` ausente significa `for_you`; `editorial` e `uploads` são
os outros valores conhecidos. O valor é código extensível: nome desconhecido
não é normalizado no parse e o core responde `invalid_request`, sem cair de
volta no feed padrão. `limit` continua sendo limite por SEÇÃO. Entram também
`section_layouts::COMPACT` (`compact`) e `section_kinds::RECENTLY_PLAYED`
(`recently_played`), usados pelo normalizador do core.

`settings.get` e `settings.set` valem para `cover.quality`, `cover.animated`
(bool), `cover.cache_budget_mb` e, desde a v1.25, `scrobble.enabled` (bool,
padrão `false`, opt-in do Last.fm). `cover.quality` está
depreciada: `settings.get` devolve sempre `"maximum"`; `settings.set` aceita os
quatro valores de 1.18 (`economy`, `standard`, `high`, `maximum`) e devolve
`"maximum"`, que é o efeito real. Remoção prevista para a 2.0. `cover.animated`
continua ligando e desligando a capa animada. `cover.cache_budget_mb` aceita
`256`, `1024`, `10240` ou `30720` MiB (padrão `1024`); imagem e clipe dividem o
orçamento. Valor fora do conjunto responde `invalid_request`. Qualquer outra
chave segue `unsupported_method`; os fixtures `settings.get.json` e
`settings.set.json` provam o erro tipado, não um resultado inventado.

## Correlação de resposta

`response.method` é opcional desde a v1.4.

- `id` continua sendo a correlação obrigatória.
- Servidor novo deve preencher `method` com o método do request.
- Cliente deve aceitar response sem `method`, inclusive de engine v1.0–v1.3.
- `method` não substitui `id` e não muda a regra de `result` ou `error`.

## Sequência de eventos

`event.seq` é opcional desde a v1.4. `status.seq` usa a mesma semântica.

- `seq` é monotônico por conexão, começa em qualquer valor e nunca diminui.
- Evento filtrado pelo servidor (família fora da assinatura da sessão) não
  avança o contador: a sequência observada continua contígua; servidor é a
  fonte da contagem. Registro em
  [specs/2026-11-04-params-and-seq.md](specs/2026-11-04-params-and-seq.md).
- Cliente não assume contiguidade como contrato universal; trata `seq` como
  ordem de entrega, não como índice de fila de eventos.
- `status.seq` é o último `event.seq` refletido no snapshot. Cliente pode usar
  o valor para descartar snapshot antigo; ausente significa desconhecido.
- `seq` ordena eventos, não requests ou responses. Response continua ordenada
  por `id`.

## Eventos

| Evento | Quando |
| --- | --- |
| `playback.state` | play, pause, resume, seek, stop, troca de faixa, rebuffer e fim; `buffering` opcional (v1.3); `position_ms` e `duration_ms` opcionais (v1.8); `source` opcional (v1.11); `repeat` opcional (v1.13, eco de `repeat.set`); `volume?` e `muted?` opcionais (v1.16) |
| `track.started` | nova faixa com formato e device; `device_id` e `mode` opcionais (v1.1); `quality_tier` e `quality_label` opcionais (v1.11); metadados opcionais `title`, `artist`, `album`, `image_id`, `duration_ms` (v1.13, sem `images`); `output?`, `converted?` e `fallback?` (v1.13) |
| `track.ended` | fim ou troca |
| `position` | posição periódica |
| `queue.changed` | fila alterada |
| `device.changed` | device alterado |
| `device.lost` | device desconectado durante a reprodução (v1.1) |
| `device.recovered` | device reaberto após queda, com `mode` (v1.1) |
| `output.fallback` | modo exclusivo recusado; saída passa para `shared` (v1.1) |
| `playback.denied` | `reason` + `detail`; recusa de playback com motivo tipado (v1.2) |
| `auth.changed` | `state` (`pending`, `logged_in`, `logged_out`, `failed`), `login_id`, `reason` e `auth` opcionais (v1.5); `auth.profile` opcional (v1.14) |
| `library.recentsChanged` | agregado de recentes mudou; sem payload; o cliente refaz `library.recents` (v1.19) |
| `library.historyChanged` | execução elegível gravada no histórico; sem payload; o cliente refaz `library.history` (v1.20) |
| `error` | falha recuperável |

`auth.changed` com `state: failed` traz `reason`: `expired`, `denied`,
`cancelled`, `network` ou `internal`. `logged_in` e `logged_out` trazem `auth`.
`state` e `reason` são códigos string extensíveis; valor desconhecido é tratado
como falha ou saída genérica, nunca rejeitado. O evento só é emitido quando o
estado muda: `auth.logout` sem sessão e sem login pendente não emite nada.

`AuthState.profile` (v1.14, definido em
[specs/2026-11-06-auth-user-profile.md](specs/2026-11-06-auth-user-profile.md))
carrega o usuário logado: `UserProfile` tudo opcional (`username?`,
`first_name?`, `last_name?`, `display_name?`, `email?`, `email_verified?`,
`artist_id?`). `display_name` é derivado no core (`firstName + lastName`,
senão `username`, senão ausente); a UI nunca infere nome e desabilita o
controle sem nome (R2/R8). `email` cruza o wire por decisão do dono, mas a UI
não lê nem exibe email nesta fatia. Cliente só lê `profile` com
`hello.protocol.minor >= 14`; servidor v1.13 ou anterior nunca envia e
cliente antigo ignora o campo.

Eventos são enviados sem `subscribe` na v1. Todos podem carregar `seq`
opcional (v1.4).

`position` é emitido enquanto o estado é `Playing` e não há `buffering`. O alvo
é uma amostra por segundo, com no máximo quatro por segundo; o engine pode
emitir menos sob carga. O evento também é emitido logo após `play`, `resume` e
`seek`. Não é emitido em `Paused` ou `Stopped`, nem com `buffering == true`
(v1.13: congela o ponteiro em vez de interpolar sobre a espera; ao cair o
buffering, sai um `position` mais o `playback.state`). Cliente usa o último
valor recebido e não depende de intervalo exato.

Rebuffer não tem evento próprio: o campo opcional `buffering` viaja no
`playback.state` e no snapshot de `status` (v1.3). `true` indica espera por
dados; `false` indica retomada; ausente indica que o estado é desconhecido ou
não se aplica.

Payloads são structs tipadas no módulo `payloads` do crate. `Event::with_payload`
serializa e `Event::payload::<T>()` lê; payload incompatível devolve
`invalid_message`. `track.started` sem `device_id` e `mode` (v1.0) continua
válido.

Estado, modo, repeat, qualidade e motivo de negação são códigos string
extensíveis (`playback_states`, `output_modes`, `repeat_modes`), nunca enums
fechados no wire. Valor desconhecido é preservado e ignorado onde não se
aplica, nunca rejeitado.

## Qualidade

`Quality` é código aberto. `Low`, `High`, `Lossless` e `HiResLossless` são os
degraus conhecidos, em ordem crescente. `Unknown(valor)` preserva qualquer
código futuro.

- `rank` devolve `None` para `Unknown`; `is_known` responde o booleano.
- `Unknown` ordena abaixo de `Low`, então nunca vence a seleção automática.
- `min` ignora `Unknown`: um valor desconhecido não sobe nem desce o teto.
- `highest` escolhe o maior degrau conhecido e devolve `None` se só houver
  valores desconhecidos.
- Teto calculado com `min` nunca vira `Unknown`; `Unknown` não é alvo
  automático de playback.
