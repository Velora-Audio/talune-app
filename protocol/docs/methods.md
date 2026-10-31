# Métodos e eventos

## Handshake

| Tipo | Direção | Campos |
| --- | --- | --- |
| `hello` | servidor para cliente | `protocol`, `server`, `capabilities` |
| `hello` | cliente para servidor | `protocol`, `client` |

## Comandos

| Método | Params | Resultado |
| --- | --- | --- |
| `ping` | — | `pong` |
| `status` | — | snapshot do player; `device_id`, `mode` e `fallback_reason` opcionais (v1.1), `buffering` opcional (v1.3) |
| `search` | `query`, `limit` | resultados |
| `suggest` | `query`, `limit` | sugestões |
| `track` | `id` | metadados |
| `lyrics` | `track_id` | texto e sincronizada |
| `play` | `tracks`, `quality`, `device`, `autoplay`, `exclusive`, `start_seconds`, `max_seconds` | ok |
| `pause`, `resume`, `stop` | — | ok |
| `seek` | `seconds` | ok |
| `next` | — | ok |
| `queue.get`, `queue.set` | fila | fila |
| `devices.list` | — | dispositivos |
| `device.select` | `device` | ok |
| `exclusive.set` | `exclusive` | ok |
| `cache.stats` | — | arquivos, bytes e idades |
| `cache.prune` | — | removidos e bytes liberados |
| `cache.clear` | — | arquivos removidos |
| `library.stats` | — | contagens |
| `library.sync` | `mode` | estatísticas |
| `auth.status` | — | `logged_in`, `tier`, `expires_at`, `country` (v1.2) |
| `settings.get`, `settings.set` | chave/valor | settings |

## Eventos

| Evento | Quando |
| --- | --- |
| `playback.state` | play, pause, stop, rebuffer, fim; `buffering` opcional (v1.3) |
| `track.started` | nova faixa com formato e device; `device_id` e `mode` opcionais (v1.1) |
| `track.ended` | fim ou troca |
| `position` | posição periódica |
| `queue.changed` | fila alterada |
| `device.changed` | device alterado |
| `device.lost` | device desconectado durante a reprodução (v1.1) |
| `device.recovered` | device reaberto após queda, com `mode` (v1.1) |
| `output.fallback` | modo exclusivo recusado; saída passa para `shared` (v1.1) |
| `playback.denied` | `reason` + `detail`; recusa de playback com motivo tipado (v1.2) |
| `error` | falha recuperável |

Eventos são enviados sem `subscribe` na v1.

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
