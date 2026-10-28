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
| `status` | — | snapshot do player |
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
| `settings.get`, `settings.set` | chave/valor | settings |

## Eventos

| Evento | Quando |
| --- | --- |
| `playback.state` | play, pause, stop, fim |
| `track.started` | nova faixa com formato e device |
| `track.ended` | fim ou troca |
| `position` | posição periódica |
| `queue.changed` | fila alterada |
| `device.changed` | device alterado |
| `error` | falha recuperável |

Eventos são enviados sem `subscribe` na v1.
