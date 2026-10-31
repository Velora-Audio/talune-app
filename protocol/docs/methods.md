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
| `status` | — | snapshot do player; `device_id`, `mode` e `fallback_reason` opcionais (v1.1), `buffering` opcional (v1.3), `seq` opcional (v1.4) |
| `search` | `query`, `limit` | resultados |
| `suggest` | `query`, `limit` | sugestões |
| `track` | `id` | metadados |
| `lyrics` | `track_id` | texto e sincronizada |
| `play` | `tracks`, `quality`, `device`, `autoplay`, `exclusive`, `start_seconds`, `max_seconds` | ok |
| `pause`, `resume`, `stop` | — | ok |
| `seek` | `seconds` | ok |
| `next`, `previous` | — | ok |
| `queue.get`, `queue.set` | fila | fila |
| `devices.list` | — | dispositivos |
| `device.select` | `device` | ok |
| `exclusive.set` | `enabled` | ok |
| `volume.set` | `volume` de 0 a 1 | ok |
| `cache.stats` | — | arquivos, bytes e idades |
| `cache.prune` | — | removidos e bytes liberados |
| `cache.clear` | — | arquivos removidos |
| `library.stats` | — | contagens |
| `library.sync` | `mode` | estatísticas |
| `auth.status` | — | `logged_in`, `tier`, `expires_at`, `country` (v1.2) |
| `settings.get`, `settings.set` | chave/valor | settings |

`volume.set` e `previous` entraram no wire na v1.4. O engine Windows ainda
responde `unsupported_method` para os dois até implementar o controle. O
cliente deve tratar o erro tipado e manter o estado anterior.

`auth.login` e `auth.logout` não estão no wire da v1.4. O login depende do
fluxo de credencial do engine e da plataforma; o contrato expõe apenas
`auth.status`, que é leitura. Um cliente que envie um desses nomes recebe
`unsupported_method`, como qualquer método desconhecido. A definição fica para
uma versão aditiva depois da spec do fluxo.

`settings.get` e `settings.set` têm request válido no schema, mas o engine
ainda responde `unsupported_method`; os fixtures de response provam o erro
tipado, não um resultado inventado. O mesmo vale para `auth.status` enquanto o
engine não implementar a leitura de sessão.

## Correlação de resposta

`response.method` é opcional desde a v1.4.

- `id` continua sendo a correlação obrigatória.
- Servidor novo deve preencher `method` com o método do request.
- Cliente deve aceitar response sem `method`, inclusive de engine v1.0–v1.3.
- `method` não substitui `id` e não muda a regra de `result` ou `error`.

## Sequência de eventos

`event.seq` é opcional desde a v1.4. `status.seq` usa a mesma semântica.

- `seq` é monotônico por conexão, começa em qualquer valor e nunca diminui.
- Lacuna não tem semântica de retry: o cliente ignora a lacuna e não assume
  contiguidade nem reenvio.
- `status.seq` é o último `event.seq` refletido no snapshot. Cliente pode usar
  o valor para descartar snapshot antigo; ausente significa desconhecido.
- `seq` ordena eventos, não requests ou responses. Response continua ordenada
  por `id`.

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

Eventos são enviados sem `subscribe` na v1. Todos podem carregar `seq`
opcional (v1.4).

`position` é emitido enquanto o estado é `Playing` e não há `buffering`. O alvo
é uma amostra por segundo, com no máximo quatro por segundo; o engine pode
emitir menos sob carga. O evento também é emitido logo após `play`, `resume` e
`seek`. Não é emitido em `Paused` ou `Stopped`. Cliente usa o último valor
recebido e não depende de intervalo exato.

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
