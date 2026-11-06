# Spec unificada — wire v1.13 para a barra do player

Data: 2026-11-05. Status: proposta, aguarda decisão do dono. Nada desta spec está implementado.

Wire atual: 1.12 (`PROTOCOL_MINOR = 12`, `talune-protocol/src/lib.rs:6`). Wire proposta: 1.13, aditiva. Crate do protocolo: `0.10.0` hoje, `0.11.0` nesta fatia. Tag `v1.13.0` só o dono cria, depois dos aceites da seção 8.

Esta spec unifica três propostas: `docs/specs/2026-11-05-v1-13-barra-player-grok.md` (G), `docs/specs/2026-11-05-v1-13-barra-player-muse.md` (M) e a branch `docs/TAURI-SVELTE-protocol-v1-13-spec` (B, cujo conteúdo novo é `docs/specs/2026-11-03-wire-v1.13-client-methods.md`, 722 linhas, commit `8f33b7a`). A base de verificação é a consolidação `talune-client/docs/specs/2026-11-05-player-fronteira-consolidada.md` (C), o ADR 0005 da raiz e o código lido nas seções 1 e 2.

Regra permanente: nada vindo de `talune-windows` (incluindo a branch `feat/nova-ui`) é canônico. Vale contrato, core, mocks atuais e ADRs. O documento `talune-client/docs/specs/2026-11-05-referencia-nova-ui-seek-volume.md` serve só como pista de lógica; medidas e estilo visual são descartados.

## 1. Tabela de contradições com veredito

Legenda: G = proposta grok, M = proposta muse, B = branch existente, C = consolidação de fronteira.

| # | Tema | O que cada uma afirma | Evidência no código | Veredito |
| --- | --- | --- | --- | --- |
| 1 | Nome do campo de `repeat.set` | G e M: `{ "mode": "Off" \| "All" \| "One" }`. B: `{ "repeat": "Off" \| "All" \| "One" }`. C §5: `{ "mode": ... }`, forma DeepSeek/GLM | `repeat_modes` publica `Off`, `All`, `One` (`talune-protocol/src/lib.rs:425-429`); snapshot usa `repeat` para o estado (`lib.rs:1386`) | G e M [CONFIRMADO] como escolha; B [REFUTADO] no nome. `repeat` já nomeia o estado no snapshot; o comando nomeia o que muda, no espírito de `exclusive.set` |
| 2 | Eco de `repeat.set` | G e M: eco em `status.repeat` e em `playback.state`. B §4: nenhum evento novo; shell relê `status` uma vez após o sucesso | `Command::SetRepeat` hoje não publica nem emite (`talune-core/crates/talune-player/src/player.rs:569-572`); `playback.state` leva posição e duração (`lib.rs:1187-1197`); `seek` já reemite posição e estado (`player.rs:1438-1460`) | Fato [CONFIRMADO]. Decisão: G e M vencem; B [REFUTADO] no polling como contrato. Emissão de `playback.state` é aditiva e segue o precedente do `seek`. Polling fica só como degradação sem assinatura |
| 3 | `track` tipado na v1.13 | G: resultado de `track` vira `TrackDetail` normalizado no core. M: `track` segue cru na 1.13; só metadados opcionais em `track.started`; retipagem completa fica para minor seguinte. B: nada sobre `track` | Despacho repassa `Value` cru (`talune-engine-dispatch/src/lib.rs:271-278`; `talune-api/src/v1.rs:424-430`); normalização madura só existe no catálogo (`talune-api/src/catalog.rs:1180-1257`, TRACK em `:1222-1247`); ADR 0005 R2 exige derivado tipado, e segredo nunca cruza para o WebView | Lacuna [CONFIRMADA]. Decisão: G vence; M [REFUTADO] neste ponto. Sem `TrackDetail` a barra não pinta faixa sem que o shell interprete JSON cru, o que a R2 proíbe. O aperto exige aceite do dono (seção 8) |
| 4 | Metadados em `track.started` | G: `title?`, `artist?`, `album?`, `image_id?`, sem `images` no evento. M: os mesmos mais `duration_ms?`. C §5: mínimo `image_id?`, completo se o dono aprovar | `TrackStarted` hoje não tem metadado (`lib.rs:1200-1216`); `ImageTemplate.url_for` recusa id vazio ou com `://` (`lib.rs:1091-1101`) | Lacuna [CONFIRMADA]. Decisão: união G+M menos `images`: `title?`, `artist?`, `album?`, `image_id?`, `duration_ms?`. `images` só no resultado de `track` |
| 5 | Formato de `output` e `fallback` | G: `output` só com formato negociado; `converted?` no pai; `fallback?` sem `message`; `bit_perfect` segue no pai. M: `output` com `mode`, `bit_perfect` dentro, `device_id?`, `device_name?`, `converted?`, `fallback?` | `format` do snapshot é o fluxo decodificado (`talune-audio/windows/sidecar/src/win.rs:197,365-368`); shared abre com `autoconvert: true` (`win.rs:669-677`); porta `Output` tem `format`, `mode`, `bit_perfect`, `fallback` (`talune-audio/interface/src/lib.rs:76-89`); `OutputFallback` tem `message` (`lib.rs:1340-1345`) | Fato [CONFIRMADO]. Decisão: G vence; M [REFUTADO] no formato. `mode`, `bit_perfect` e `device` já existem no pai; repeti-los dentro de `output` cria duas fontes de verdade. `message` fica só no evento `output.fallback`, que já existe |
| 6 | `One` com `next` manual | G: propõe avançar como `Off`, decide na seção 7. M: `next` manual sempre avança; `One` vale só no fim natural. B §4: no fim da faixa `One` reabre a mesma faixa (só fim natural). C C4: hoje o core repete | `following` devolve o mesmo índice em `One` (`player.rs:867-877`); `skip` usa `following` (`player.rs:1416-1436`) | Comportamento atual [CONFIRMADO] (repete). Decisão: G e M vencem; B omisso no manual. `next` manual avança como `Off`; `One` vale só no fim natural |
| 7 | `position` durante buffering | G: vale a doc, código passa a suprimir. M: vale o código, doc é corrigida. C C12: os três documentos erram o detalhe | Doc diz "enquanto `Playing` e não há `buffering`" (`docs/methods.md:216-220`); código emite com `status == Playing` sem checar `buffering` (`player.rs:1870-1875`) | Divergência [CONFIRMADA]. Decisão: G vence; M [REFUTADO]. `buffering` viaja em `playback.state` e no snapshot; suprimir `position` congela o ponteiro e evita interpolação sobre espera. A barra precisa do congelamento, não do tick |
| 8 | Entrega dos eventos ao vivo | G: pump no composition root; shell segura um `Client` com `session.open` + `subscribe`, comando e evento na mesma sessão. M: conexão de assinatura persistente no shell, tradução mecânica para evento Tauri. B: nada | Shell abre um pipe por comando e descarta o que não é response com `id = 1` (`talune-client/src-tauri/src/engine.rs:193-288`); `talune-engine-pipe` tem `Client`, `session.subscribe` e sink (`crates/talune-engine-pipe/src/lib.rs:13-16`; `session.rs:34-36`); servidor emite por família inscrita (`talune-audio/windows/sidecar/src/session/server.rs:349-355`); ponte de eventos pendente (`talune-client/docs/status.md:73-76`) | Fatos [CONFIRMADOS]. Decisão: G e M compatíveis e ambas adotadas. Uma sessão por processo de UI com `session.open` + `subscribe` nas famílias `playback`, `track`, `position`, `queue`, `device`, `output`; comandos e eventos na mesma sessão com um só `seq`; polling de `status` como degradação |
| 9 | Seek e volume: contrato 1.12 basta | G: basta; trava de exclusivo fica interna, explicar é polish. M: basta; campos novos são melhoria. B: nada | `VolumeSetParams` com `volume` + `force?` (`lib.rs:1310-1314`); snapshot com `volume` + `volume_forced` (`lib.rs:1387,1408`); `force: true` trava saída em 1.0 em qualquer modo (`docs/methods.md:47-55`); `set_volume` sobrescreve e trava em 1.0 (`player.rs:575-578`); `volume_locked` é função interna (`player.rs:1905-1907`); `muted` não existe no fio | Fatos [CONFIRMADOS]. Decisão: G e M vencem. Contrato 1.12 move o slider; falta só o eco (emissão de `playback.state` em `SetVolume`/`SetRepeat`, aditivo). `muted`, `volume_preferred`, `volume_locked` e motivo ficam fora (seção 4) |
| 10 | Escopo de shuffle | C §5 e B §7: implementam o escopo na v1.13. G: adia (sem `scope` já embaralha). M: próxima minor | Spec pronta e sem implementação (`2026-11-02-queue-shuffle-scope.md`); `QueueShuffleParams` só tem `seed` e `pivot` (`lib.rs:1238-1243`); `QueueState` não conhece escopo (`dispatch/src/queue.rs:8-67`); `source` existe desde v1.11 (`lib.rs:1176-1184`, despacho `:197,210`) | Spec pronta [CONFIRMADA]; implementação ausente [CONFIRMADA]. Decisão: C e B vencem; G e M [REFUTADOS] no adiamento. Sortear por aba na UI sem o escopo no core viola R6; a origem exibida na barra (`source`) só é honesta quando o engine resolve o item |
| 11 | `auth.cancel` e cursor de `search` (só B) | B §§5-6: `auth.cancel` e cursor opaco de `search` na v1.13. G e M: fora | `auth_failures::CANCELLED` existe (`lib.rs:443-449`); `search` não tem `cursor`; cursor opaco já existe em `catalog.more` (`docs/methods.md:45`) | Fatos [CONFIRMADOS]; vínculo com a barra [NÃO VERIFICÁVEL] como pré-requisito. Decisão: fora da v1.13 (seção 4). Viram specs próprias |
| 12 | `settings.get`/`settings.set` reais (só B §8) | B: engine dono de seis chaves, shell dono de `ui.*`. G e M: fora | Métodos existem no wire (`lib.rs:296-297`); despacho sem ramo cai em `unsupported_method` (`dispatch/src/lib.rs:326-329`); persistência de fila guarda `repeat` e `seed`, não volume (`2026-11-01-queue-persistence.md:85-99`) | Fatos [CONFIRMADOS]. Decisão: G e M vencem; B [REFUTADO] nesta fatia. Persistência é funcionalidade própria, não pré-requisito visual; `repeat` vive em memória com eco em `status.repeat` |

## 2. Resoluções obrigatórias com evidência

(a) `position` durante buffering. O código só checa `status == Playing` (`player.rs:1870-1875`); `buffering` não entra na guarda. A doc proíbe o tick com buffering (`docs/methods.md:216-220`). O consolidado afirma o check único e está correto. Veredito: código emite, doc proíbe. Vale a doc. O player passa a suprimir `position` com `buffering == Some(true)` e emite um `position` quando o buffering cai, mais o `playback.state` que já existe. Pausa e `Stopped` seguem sem `position`.

(b) `bit_perfect` e `format` fonte contra saída. `WasapiOutput` guarda `format: source` (`win.rs:197`) e `format()` devolve esse valor (`win.rs:365-368`); `bit_perfect()` devolve só `mode == Exclusive` (`win.rs:374-376`). Shared negocia com `autoconvert: true` (`win.rs:669-677`), então o device pode reamostrar sem o snapshot saber. CoreAudio exige exclusivo mais formato e canais (`apple/apple-audio/src/format.rs:37-39`). Veredito: o campo `format` do snapshot e de `track.started` é a fonte decodificada; documentar isso sem renomear (renomear é major). `bit_perfect` passa a exigir modo exclusivo mais igualdade campo a campo (`sample_rate`, `channels`, `bits`, `valid_bits`) nas duas plataformas. O formato negociado viaja em `output?`, calculado no core a partir da porta de áudio.

(c) `One` com `next` manual. Hoje `skip` usa `following` e `One` repete (`player.rs:871-872,1416-1426`). Veredito: fato confirmado. Decisão: `next` manual avança como `Off`; `One` vale só no fim natural. O ramo de `skip`/`following` separa avanço manual de fim natural; o wire não muda.

(d) Entrega dos eventos ao vivo. O transporte tem sessão com `open`, `subscribe` por família e `seq` único (`talune-engine-pipe/src/lib.rs:13-16`; `session.rs`). O shell hoje abre um pipe por comando e descarta eventos (`engine.rs:193-288`). Veredito: eventos são entregues pelo `talune-engine-pipe` via `session.open` + `session.subscribe`; o composition root publica e o shell segura um `Client` persistente por processo de UI. Sem inscrição não há evento na v1; polling de `status` é a degradação documentada. Nenhum canal novo sem inscrição.

(e) `TrackDetail` completo contra mínimos em `track.started`. O `track` cru não pode cruzar para o WebView (ADR 0005 R2 e invariante de segredo do cliente). Veredito: `track` devolve `TrackDetail` normalizado no core; `track.started` carrega só os opcionais `title?`, `artist?`, `album?`, `image_id?`, `duration_ms?`, sem `images`. O molde `images` viaja só no resultado de `track` e nas páginas de catálogo.

(f) Seek e volume. `SeekParams.seconds` (`lib.rs:1297-1299`) e `VolumeSetParams` com `force?` (`lib.rs:1310-1314`) bastam; o snapshot já devolve `volume` e `volume_forced` (`lib.rs:1387,1408`). O que falta para reconciliar o eco é emissão: `SetVolume` e `SetRepeat` não emitem (`player.rs:569-578`) enquanto `seek` emite posição e estado (`player.rs:1458-1460`). Veredito: contrato 1.12 basta com um acréscimo aditivo de emissão — `playback.state` após `volume.set` e `repeat.set`. Sem `volume_forced`, a trava de exclusivo; sem `muted`, sem motivo de trava, sem campos novos de volume.

(g) Escopo de shuffle. A spec `2026-11-02-queue-shuffle-scope.md` cobre contrato, regras por `kind`, persistência de seed/pivô/escopo e fixtures; nada está implementado (`QueueShuffleParams` sem `scope`, `QueueState` sem escopo). Veredito: especificado [CONFIRMADO], implementado não. Entra na v1.13 porque o sorteio por aba é regra que valeria por alvo se ficasse na UI (R6), e a origem exibida na barra (`source`) só é honesta quando o engine resolve o item.

## 3. Contrato proposto (wire 1.13, tudo aditivo)

Regra transversal, já do protocolo: minor só adiciona campo opcional, método ou capability; campo desconhecido é ignorado; valor desconhecido em comando de estado responde `invalid_request` sem alterar estado; método ausente em engine antigo responde `unsupported_method`; código extensível é string; cliente só envia campo novo quando `hello.protocol.minor >= 13`.

### 3.1 `repeat.set` (método novo)

Params `{ "mode": "Off" | "All" | "One" }`, códigos capitalizados de `repeat_modes`. Resultado `{}`. Idempotente: repetir o modo vigente devolve sucesso sem efeito extra. `mode` ausente, de outro tipo ou desconhecido responde `invalid_request` com o repeat anterior intacto. Fila vazia aceita e ecoa; repeat é estado do player, não da fila.

Eco: `status.repeat` continua obrigatório; `playback.state` ganha `repeat?`. Ausente significa engine antigo ou desconhecido. O cliente nunca devolve código desconhecido em `repeat.set` e desenha ícone neutro.

```json
{
  "type": "request",
  "id": 4,
  "method": "repeat.set",
  "params": { "mode": "All" }
}
```

```json
{
  "type": "response",
  "id": 4,
  "method": "repeat.set",
  "result": {}
}
```

```json
{
  "type": "event",
  "seq": 8,
  "method": "playback.state",
  "params": {
    "status": "Playing",
    "position_ms": 42000,
    "duration_ms": 215000,
    "repeat": "All"
  }
}
```

Fixtures a criar: `fixtures/requests/repeat.set.json`; `fixtures/responses/repeat.set.json`; `fixtures/responses/repeat.set.invalid.json`. No mesmo PR, o valor de exemplo de `repeat` em `fixtures/responses/status.json` passa de `"off"` para `"Off"`, para bater com o engine; o schema aceita os dois e não há quebra.

### 3.2 `track` devolve `TrackDetail`

Params `{ "id": i64 }` inalterados. Resultado tipado, com campos opcionais; `fixtures/responses/track.json` (`id` + `title`) continua válido porque o schema mantém `additionalProperties: true`. Engine 1.13 não reemite chave fora da tabela. O aperto exige aceite do dono (seção 8).

| Campo | Tipo | Regra |
| --- | --- | --- |
| `id` | integer | igual ao 1.12, nunca string |
| `title` | string | nome da faixa |
| `artist` | string | nome para exibição; ausente é desconhecido |
| `album` | string | título do álbum, não o id |
| `image_id` | string | id opaco, nunca URL; vazio ou com `://` é descartado |
| `duration_ms` | integer maior ou igual a 0 | desconhecida: campo omitido |
| `images` | `ImageTemplate` | só neste resultado; molde com `{id}` e `{size}`, sem query assinada |

Normalização no core, reaproveitando o caminho `TRACK` de `item_from_v1` (`talune-api/src/catalog.rs:1222-1246`); chave fora da tabela é descartada antes do fio. O player ganha porta opcional de metadado, injetada pelo composition root, com default ausente; sem ela, o evento sai sem metadado e a barra pode chamar `track` uma vez. O shell nunca vê `Value` cru.

Fixture a criar: `fixtures/responses/track.detail.json`. Não apagar `fixtures/responses/track.json`.

```json
{
  "type": "response",
  "id": 1,
  "method": "track",
  "result": {
    "id": 1,
    "title": "Faixa",
    "artist": "Artista",
    "album": "Álbum",
    "image_id": "aa-bb-cc",
    "duration_ms": 215000,
    "images": {
      "url": "https://images.example/images/{id}/{size}x{size}.jpg",
      "sizes": [80, 160, 320, 640]
    }
  }
}
```

### 3.3 `track.started` com metadados opcionais

Evento existente; cliente 1.12 ignora os campos novos. Campos novos, todos opcionais e omitidos quando desconhecidos: `title`, `artist`, `album`, `image_id`, `duration_ms`. Sem `images` no evento. O formato achatado (`sample_rate`, `channels`, `bits`, `valid_bits`) continua sendo a fonte decodificada (seção 3.4).

Fixture a criar: `fixtures/events/track.started.meta.json`. O fixture 1.12 continua válido.

```json
{
  "type": "event",
  "seq": 2,
  "method": "track.started",
  "params": {
    "track_id": 1,
    "index": 0,
    "sample_rate": 44100,
    "channels": 2,
    "bits": 16,
    "valid_bits": 16,
    "bit_perfect": false,
    "device": "Saída",
    "mode": "shared",
    "title": "Faixa",
    "artist": "Artista",
    "album": "Álbum",
    "image_id": "aa-bb-cc"
  }
}
```

### 3.4 Selo honesto: fonte, `output?`, `converted?`, `fallback?`, `bit_perfect`

Os campos achatados de formato no snapshot e em `track.started` são a fonte decodificada; documentar sem renomear. Campos novos, todos opcionais; ausência significa desconhecido, nunca "igual à fonte".

`output?` carrega só o formato negociado: `sample_rate`, `channels`, `bits`, `valid_bits`, inteiros maiores ou iguais a 0. Sem `mode`, `device` ou `bit_perfect` dentro: já estão no pai. Ausente quando a saída não está aberta ou o formato negociado não é observável.

`converted?`, calculado no core: ausente sem `output` ou sem formato conhecido; `false` quando fonte e saída são iguais nos quatro campos; `true` quando algum difere. A UI mapeia `bit_perfect`, `converted`, `quality_tier` e `volume` para texto; não compara formato nem produz terceiro bool (R2).

`fallback?`, no snapshot e em `track.started`: `{ requested_mode, mode, code }` com códigos `device_busy`, `format_unsupported`, `device_not_found`. Sem `message` neste objeto; o evento `output.fallback` continua com `message` e o campo legado `fallback_reason` não é reescrito nesta minor.

`bit_perfect` significa exclusivo mais formato negociado igual ao decodificado nos quatro campos. Shared é sempre falso. Volume do app e tier não entram no bool; ganho do device não é verificado e o tooltip declara isso. WASAPI adota a igualdade; CoreAudio troca `holds` por igualdade no mesmo PR da árvore Apple.

```json
{
  "sample_rate": 96000,
  "channels": 2,
  "bits": 24,
  "valid_bits": 24,
  "bit_perfect": false,
  "mode": "shared",
  "output": {
    "sample_rate": 48000,
    "channels": 2,
    "bits": 24,
    "valid_bits": 24
  },
  "converted": true,
  "fallback": {
    "requested_mode": "exclusive",
    "mode": "shared",
    "code": "format_unsupported"
  }
}
```

Fixtures a criar: `fixtures/responses/status.output.json`; `fixtures/events/track.started.output.json`. Não entram: `codec`, `bitrate_kbps`, `quality_requested`, volume do device, evento `output.changed`.

### 3.5 `previous` com regra de 3 s (sem campo novo)

Regra no core (`player.rs:1404-1414` hoje sempre volta). Com `position_ms > 3000`: `seek(0)` na mesma faixa, sem `track.ended`, com `position` e `playback.state`. Com `position_ms <= 3000`: volta uma faixa do início, com `track.ended.completed = false`; na primeira faixa, `seek(0)`. Vale em `Playing` e `Paused`; usa a posição do snapshot; a constante mora no player, nunca no fio nem no cliente. Muda efeito sem mudar forma; exige aceite do dono (seção 8). `docs/methods.md:47-49` é atualizado na mesma fatia.

### 3.6 Duração, fim de fila e `position` no buffering (sem campo novo)

`duration_ms = 0` no ponteiro (`position`, `playback.state`, `status`) significa desconhecida; a barra fica indeterminada, sem seek proporcional. `total_frames = None` hoje publica duração igual à posição (`player.rs:1891-1894`); passa a publicar 0. Faixa sem amostra (`total_frames = Some(0)`) continua falhando com `decode_failed` (`player.rs:761-763`), então 0 segue livre.

Fim natural da fila: `Stopped` guarda a última posição ouvida e a duração conhecida; não publica `(0, 0)` (`player.rs:1214-1222,1881-1898`). Troca manual publica `completed = false` e a faixa nova começa em 0.

`position` não sai com `buffering == Some(true)`; ao cair, sai um `position` mais o `playback.state`. Depois de `play`, `resume` e `seek`, um `position` imediato quando não há buffering.

Fixture a criar: `fixtures/events/position.unknown.json` com `duration_ms: 0`. O fixture antigo permanece.

### 3.7 Emissão em `volume.set` e `repeat.set` (sem campo novo)

`SetVolume` e `SetRepeat` passam a publicar o snapshot e emitir `playback.state` no mesmo turno, mesmo sem mudança de modo, seguindo o precedente do `seek`. Comportamento aditivo: cliente 1.12 ignora o evento extra na mesma forma. É o eco que o shell usa para reconciliar slider e ciclo de repeat sem reler `status`.

### 3.8 `queue.shuffle` com `scope` (campo novo, spec antiga adotada)

Adota `docs/specs/2026-11-02-queue-shuffle-scope.md` sem mudar o desenho: `scope?: { kind, seed? }` com `kind` em `tracks | favorites | albums | artists | playlists`; sem `scope`, o método é exatamente o da v1.10/v1.11. Com `scope`, o engine resolve o item, monta a fila e devolve `source` obrigatório; `queue.get`, `queue.unshuffle`, `playback.state` e `status` ecoam. `kind` desconhecido responde `invalid_request`. Cliente só envia `scope` com `hello.protocol.minor >= 13`; abaixo disso mantém o sorteio local, porque engine antigo ignoraria o campo e embaralharia a fila atual.

Fixtures a criar: requests `queue.shuffle.scope.tracks.json`, `.favorites.json`, `.albums.json`, `.artists.json`, `.playlists.json`; responses `queue.shuffle.scope.json` com `source`, `queue.get.scope.json`; erros `queue.shuffle.scope.invalid.json`, `.not_found.json`, `.unauthorized.json`.

## 4. Fora de escopo, com motivo

| Adiado | Motivo | Por que não bloqueia a barra |
| --- | --- | --- |
| `favorite.set` | Nenhum método de escrita no fio; três formas incomparáveis nas propostas | Botão nasce desabilitado com tooltip; leitura de favoritos via `library.query` já atende exibição |
| Letra normalizada | Resultado cru com schema aberto; barra não renderiza letra | UI ignora até a retipagem; sem `Value` cru no WebView |
| `settings.get`/`settings.set` reais | Despacho responde `unsupported_method`; persistência é funcionalidade própria | Repeat e volume da sessão vivem no player; disco não desenha controle |
| `muted` no fio | Não existe em params nem snapshot; divergência entre propostas sem decisão | `volume.set` e `status.volume` movem o slider; mudo local com prazo é provisório documentado no cliente |
| `volume_preferred`, `volume_locked`, `volume_lock_reason` | UI distingue a trava por `volume_forced` e `mode`, que já existem | Explicar a trava é polish, não bloqueio |
| `auth.cancel` | Independente da barra; só B propõe | Vira spec própria; `auth.logout` segue cancelando pendente sem sessão |
| Cursor e `seed` de `search` | Independente da barra; só B propõe | Vira spec própria; sem paginação a UI mostra a primeira página |
| `codec`, `bitrate_kbps`, `quality_requested`, volume do device, `output.changed` | Inflam o contrato sem pintar controle | Selo honesto sai com `output`, `converted` e `fallback` |

Persistência de repeat em disco também fica fora: memória do player mais `status.repeat` bastam; restart volta ao default `Off` e o cliente não grava repeat em disco nem em estado de UI (R3). `talune-design` não muda.

## 5. Mudanças por repositório

Ordem: protocolo, core, áudio, design, cliente. Áudio não espera o protocolo: não fala a wire; o adapter no cliente espera os dois.

### 5.1 `talune-protocol`

Arquivos: `src/lib.rs` (`PROTOCOL_MINOR = 13`; `methods::REPEAT_SET`; `RepeatSetParams` com `mode`; `QueueShuffleScope` e `scope?` em `QueueShuffleParams`; campos opcionais em `PlaybackState` (`repeat?`), `TrackStarted` (metadados), `StatusSnapshot` (`repeat` já existe; `output?`, `converted?`, `fallback?`); structs `TrackDetail`, `NegotiatedFormat`, `FallbackInfo` sem `message`); `schema/v1/message.schema.json`; `src/fake.rs`; `docs/methods.md`; `CHANGELOG.md` com entrada `## [1.13.0]` e versão do crate; `Cargo.toml` `0.10.0` para `0.11.0`; fixtures da seção 3.

Testes primeiro: round-trip de `RepeatSetParams` com `Off`/`All`/`One`; `mode` ausente ou `"off"` recusa; `track.json`, `status.json` e `track.started.json` 1.12 validam contra o schema novo; `track.detail.json` valida sem chave fora da tabela; `status.output.json` valida com `output`, `converted` e `fallback` sem `message`; `playback.state` com e sem `repeat` valida; `queue.shuffle` com `scope` exige `source` na resposta.

Gate: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`. Sem segredo em fixture.

### 5.2 `talune-core`

Arquivos: `crates/talune-engine-dispatch/src/lib.rs` (ramos `repeat.set` e `queue.shuffle` com `scope`; `track` passa pelo normalizador em vez de `Ok(client.track(id))`); `crates/talune-api/src/catalog.rs` (normalização ao lado de `item_from_v1`); `crates/talune-player/src/player.rs` (`previous` com 3 s; duração 0; retenção no fim; guarda de `emit_position`; `SetRepeat`/`SetVolume` publicam e emitem; `skip` separado de `following` para `One`; preenche `output`, `converted`, `fallback`, metadados); `crates/talune-player/src/output.rs` (porta `negotiated_format()` com default `None`); `Cargo.toml` (protocolo `0.10.0` para `0.11.0`; versão do core `0.1.1` com porta default).

Testes primeiro no player e no despacho: `previous` com 3001 ms não muda o índice e busca 0; com 3000 ms volta uma faixa; na primeira faixa com posição menor ou igual busca 0; duração desconhecida publica 0; fim natural publica `Stopped` com posição final e duração conhecida; `buffering = Some(true)` não emite `position`, ao cair emite um; `repeat.set` válido muda `status.repeat` e emite `playback.state`, inválido devolve `invalid_request` sem mudar estado; `One` com `next` manual avança; normalizador descarta chave desconhecida e `image_id` com `://`; `negotiated_format() = None` força `bit_perfect` falso e omite `output` e `converted`; escopo resolve item, monta fila e devolve `source`.

Gate: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build --release`. Atualizar `docs/status.md` e a spec de fila só na frase do casing, sem implementar persistência.

### 5.3 `talune-audio`

Arquivos: `windows/sidecar/src/win.rs` (guardar o formato negociado ao lado da fonte; `bit_perfect()` compara; `negotiated_format()` devolve o negociado; shared sem formato observável devolve `None`); `interface/src/lib.rs` (método `negotiated_format()` na trait `Output` com default `None`); `apple/apple-audio/src/format.rs` e `coreaudio.rs` (`is_bit_perfect` exige igualdade, não `holds`).

Testes primeiro: exclusivo com formatos iguais declara verdadeiro; taxa diferente declara falso; container mais largo declara falso; shared sempre falso; `format()` continua devolvendo a fonte.

Gate Windows na raiz e gate Apple em macOS em `apple/`, incluindo `cargo build --release`. Não adicionar dependência de `talune-protocol`. Artefato `0.1.1` com default. Tag só o dono.

### 5.4 `talune-design`

Nenhuma mudança.

### 5.5 `talune-client`

O fio não ganha método de inscrição. O que falta: composição (`engine/src/root.rs`) publica os eventos de domínio já tipados para cada sessão viva com `seq` único; o shell segura um `Client` persistente por processo de UI com `session.open` + `subscribe` nas famílias `playback`, `track`, `position`, `queue`, `device`, `output`; comandos e eventos na mesma sessão. O shell traduz evento em DTO explícito (ids, textos, `image_id`, posição, duração, estado, repeat, `bit_perfect`, fonte, `output` ou ausente, código de fallback ou ausente) sem `Value` cru, sem URL assinada, sem token. Sem sessão aberta não há evento; a degradação é polling de `status`. Comando Tauri novo entra em `src-tauri/build.rs` e na capability `allow-<comando>`; comando é intenção (`repeat_set`, `queue_previous`), nunca espelho de campo. A UI chama `url_for` com molde e `image_id`; vazio não vira capa; sem logar a URL montada. O shell nunca contém a constante 3000 nem compara posição para decidir `previous`; a UI nunca compara formato para o selo.

Testes primeiro: uma sessão recebe `playback.state` e `position` sem segundo connect; DTO sem token, código de dispositivo ou URL; cliente com `protocol.minor < 13` não envia `repeat.set` nem `scope`; selo lê `bit_perfect` e `converted` sem comparação de `sample_rate` na UI ou no shell.

Gate: `npm ci`, `npm run check`, `npm run test`, `npm run build`, depois em `src-tauri` `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`. Artefato do cliente `0.2.0` se a superfície de comando cresce. Tag só o dono.

## 6. Máquina de estados do ponteiro

Autoridade: engine. A UI interpola entre eventos só no desenho e cancela a cada evento; pausa, buffering e guia oculta param a interpolação.

| Estado | `position` | `playback.state` | `duration_ms` | `previous` | Fim de faixa |
| --- | --- | --- | --- | --- | --- |
| Sem faixa | não emite | `Stopped`, posição 0 | 0 | no-op | — |
| `Playing`, sem buffering | alvo 1 Hz, teto 4 Hz; um imediato após play, resume e seek | na transição | conhecida, ou 0 se desconhecida | maior que 3000 ms: seek 0; senão volta | — |
| `Playing` com `buffering: true` | não emite | `buffering: true` com última posição | última conhecida, ou 0 | usa a última posição publicada | — |
| Buffering acabou | um evento | `buffering: false` | igual | igual | — |
| `Paused` | não emite | na transição; snapshot guarda posição | igual | mesma regra dos 3 s | — |
| Seek | um evento | um evento | igual | — | — |
| Fim natural, há próxima | para a faixa que acabou | troca | da faixa nova, após `track.started` | — | `track.ended.completed = true`, depois `track.started` em 0 |
| Fim natural, fila esgotada | não emite mais | `Stopped` com posição final retida | conhecida retida; 0 se era desconhecida | posição retida maior que 3000 ms reinicia a faixa | `completed = true`; snapshot não zera a posição |
| `next` manual | — | troca | da faixa nova | — | `completed = false`; em `One`, avança como `Off` |
| `Stopped` após stop explícito | não emite | `Stopped` | a do snapshot no momento | regra dos 3 s se há posição retida | — |

Repeat, à parte do ponteiro: `Off` para no fim; `All` volta ao índice 0; `One` reabre a mesma faixa só no fim natural. `previous` não consulta o repeat.

## 7. Riscos e reversão

| Risco | Quem quebra | Mitigação | Reversão |
| --- | --- | --- | --- |
| `previous` muda de efeito | Cliente 1.12 contra engine 1.13 | Aceite explícito do dono; sem flag, a regra não pode divergir por cliente | Reverter o commit do core; sem campo opcional para desfazer |
| `track` deixa de encaminhar chave crua | Cliente 1.12 que lia chave não publicada | Fixture publicado só tem `id` e `title`; schema segue aberto para leitura | Reverter o normalizador; o tipo opcional pode ficar |
| `bit_perfect` fica mais raro | UI 1.12 mostra menos selo verdadeiro | O campo sempre significou bit-perfect; a implementação mentia | Reverter o commit de áudio; `output` pode ficar ausente |
| `duration_ms = 0` durante playback | UI 1.12 trata 0 como vazio | Antes vinha duração igual à posição, já errado | Reverter o commit do player |
| `position` some no buffering | UI que desenhava tick na espera | A doc já proibia; a barra congela sem filtrar no shell | Reverter a guarda |
| `queue.shuffle` com `scope` em engine antigo | Cliente 1.13 sem gate de minor | Gate `hello.protocol.minor >= 13`; sem ele, sorteio local | Reverter o ramo do despacho; o params opcional pode ficar |
| Tag `v1.13.0` cedo demais | Não há PATCH de wire; campo publicado não sai sem major | Não taguear antes dos aceites da seção 8; tag não se move nem se apaga | Próxima minor só adiciona; correção sem forma nova é PATCH de crate |

Cliente 1.12 contra engine 1.13 ignora campo novo e nunca envia `repeat.set` nem `scope`; recebe a regra nova de `previous` e o `bit_perfect` mais estrito. Por isso o cliente novo e o commit da regra de 3 s sobem juntos; sem fallback local de 3 s no cliente.

## 8. Perguntas abertas ao dono

Cada uma bloqueia só a linha citada. O resto pode ir a PR antes da resposta, menos o ramo citado.

1. **`One` com `next` manual avança?** Hoje repete (`player.rs:871-872,1416-1426`). Recomendação: avança como `Off`; `One` vale só no fim natural. Bloqueia só o ramo do `skip`.
2. **Aceitar a regra de 3 s dentro da minor?** Muda efeito sem mudar forma. Recomendação: aceitar nesta minor; a alternativa é a regra nos cinco alvos, o que a arquitetura proíbe. Bloqueia o commit do `previous` e a tag.
3. **Aceitar o aperto do `track` dentro da minor?** Forma publicada (`id`, `title`) permanece; o engine deixa de encaminhar o objeto cru. Recomendação: aceitar; sem isso a barra não tem metadado e o shell não filtra segredo sem virar normalizador. Bloqueia o normalizador e a tag.
4. **`bit_perfect` inclui volume 1.0 e fonte não lossy?** Recomendação: não. O bool é a invariante 6 (exclusivo mais formatos iguais); volume e tier já têm campo; ganho do device fica fora, declarado no tooltip. Não bloqueia o PR de áudio se a recomendação valer até resposta contrária.
5. **CoreAudio deixa `holds` e exige igualdade?** Recomendação: sim, no mesmo ciclo; senão o selo significa coisas distintas por alvo. Bloqueia o merge da árvore Apple, não o WASAPI.
6. **Repeat em disco nesta minor?** Recomendação: não. Memória mais `status.repeat` bastam; settings e fila ficam na spec de persistência com o código maiúsculo do fio. Não bloqueia nada.
7. **Escopo de shuffle nesta minor?** Recomendação: sim, adotando a spec antiga sem redesenho; sorteio por aba na UI sem o core viola R6. Bloqueia só o ramo do despacho.
8. **Tag `v1.13.0` antes dos aceites 2 e 3?** Recomendação: não. O dono cria a tag só depois desses dois aceites. Agente não cria tag.

Fora destas perguntas, `auth.cancel`, cursor de `search`, mute, trava explicada, favorito, letra e settings não voltam para esta minor.

## 9. Ordem de entrega em PRs atômicos e tag

Um PR por repo, squash em `develop`, um commit por repo, Conventional Commits. Não commitar em `main`. Não usar `--no-verify`. Tag só o dono, e tag não existe sem entrada no `CHANGELOG.md`.

| Ordem | Repo | Branch | Commit | Tag proposta |
| --- | --- | --- | --- | --- |
| 1 | `talune-protocol` | `feat/wire-v1-13-barra` | `feat(protocol): add player-bar fields for wire 1.13` | `v1.13.0` depois dos aceites 2 e 3. Crate `0.11.0`. Wire 1.13 |
| 2a | `talune-audio` | `fix/bit-perfect-format-equality` | `fix(wasapi): report bit-perfect only when formats match` | artefato `v0.1.1`. Pode abrir em paralelo com o protocolo |
| 2b | `talune-core` | `feat/player-bar-rules` | `feat(player): normalize track detail and own bar rules` | artefato `v0.1.1` com porta default. Sobe o protocolo para `0.11.0`. O commit do `previous` espera o aceite 2 |
| 3 | `talune-client` | `feat/player-bar-events` | `feat(shell): stream engine events into the player bar` | artefato `v0.2.0` se houver comando novo. Depois do core e do áudio |
| — | `talune-design` | — | nenhum | nenhuma |

Dentro do core, se o dono ainda não respondeu a pergunta 2, o PR entra sem a regra de 3 s e um segundo PR `fix(player): restart track when previous is past 3s` entra depois do aceite. Ordem de tag, se o dono taguear: protocolo `v1.13.0`, depois core, áudio e cliente. Atualizar no mesmo commit de cada repo, quando o comportamento muda: `CHANGELOG.md`, `docs/status.md` e, no protocolo, `docs/methods.md`.

## 10. Destino das propostas originais e da branch existente

| Origem | Destino |
| --- | --- |
| G (`2026-11-05-v1-13-barra-player-grok.md`) | Base principal desta unificação. Mantida como registro de análise; considerada substituída por esta spec sem edição |
| M (`2026-11-05-v1-13-barra-player-muse.md`) | Alternativa arquivada como registro. Dela vêm o `duration_ms?` em `track.started`, a conexão de assinatura persistente e a degradação por polling; o debate doc contra código no buffering fica registrado na linha 7 da seção 1. Mantida sem edição |
| B (branch `docs/TAURI-SVELTE-protocol-v1-13-spec`, conteúdo novo `2026-11-03-wire-v1-13-client-methods.md`) | Arquivar após extração. `repeat.set` (com o campo renomeado para `mode`), `queue.shuffle` com `scope` e a matriz de compatibilidade são absorvidos por esta spec. `auth.cancel` (§5) e cursor de `search` (§6) saem como specs próprias futuras; `settings.get`/`settings.set` reais (§8) saem como spec de persistência. Recomendação ao dono: apagar a branch após a extração. Nenhuma linha da branch entra sem passar pelo gate da seção 5 |

## 11. Fontes lidas

- `talune-protocol/src/lib.rs` (versão `:6`; métodos `:280-344`; `repeat_modes :425-429`; `ImageTemplate :1075-1101`; `PlaybackState :1186-1197`; `TrackStarted :1200-1216`; `Position :1226-1229`; `VolumeSetParams :1310-1314`; `StatusSnapshot :1375-1409`)
- `talune-protocol/docs/methods.md` (`:15`, `:23`, `:47-55`, `:194-235`), `docs/specs/2026-11-01-queue-shuffle.md`, `2026-11-02-queue-shuffle-scope.md`, `2026-11-02-quality-set.md`, `2026-11-02-playback-source-quality.md`, `2026-11-04-params-and-seq.md`, `2026-10-31-protocol-audit.md`
- `talune-protocol` branch `docs/TAURI-SVELTE-protocol-v1-13-spec`: commit `8f33b7a` lido por blob (`9243af6`), stat contra `develop`
- `talune-core/crates/talune-engine-dispatch/src/lib.rs` (`:110-331`), `src/queue.rs` (`:8-89`)
- `talune-core/crates/talune-player/src/player.rs` (`SetRepeat/SetVolume :569-578`; `following :867-877`; fim de fila `:1204-1223`; `previous :1404-1414`; `skip :1416-1436`; `seek :1438-1460`; `position :1881-1903`; `emit_position :1870-1875`; `publish :1909-1952`)
- `talune-core/crates/talune-engine-pipe/src/lib.rs` (`:1-27`), `src/session.rs` (sessão, subscribe, seq)
- `talune-audio/interface/src/lib.rs` (`:76-89`), `windows/sidecar/src/win.rs` (`:39-52`, `:152-213`, `:365-388`, `:640-688`), `apple/apple-audio/src/format.rs` (`:18-38`)
- `talune-client/src-tauri/src/engine.rs` (`:193-288`), `engine/src/root.rs` (`:245-302`), `docs/status.md`
- `talune-client/docs/specs/2026-11-05-player-fronteira-consolidada.md`, `2026-11-05-barra-do-player.md`
- `docs/adr/0005-hard-layer-rule-client-vs-rust.md`, ADR 0003 (versionamento wire/artefato)
