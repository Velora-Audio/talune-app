# Wire format

- UTF-8, uma mensagem JSON por linha.
- Linha vazia é ignorada.
- Frame máximo: 8 MiB. Acima disso a conexão encerra.
- `id` é inteiro monotônico por conexão.
- Requests são serializados por conexão na v1.
- O servidor fala primeiro.
- Nenhum campo binário; bytes usam base64 quando necessário.

## Ordem

```
servidor  hello
cliente   hello
cliente   request
servidor  response
servidor  event
```

Campos opcionais da v1.4:

| Campo | Onde | Regra |
| --- | --- | --- |
| `method` | `response` | ecoa o método do request; ausente é válido e a correlação fica só no `id` |
| `seq` | `event` | monotônico por conexão; evento filtrado pelo servidor não avança o contador |
| `seq` | `response.result` de `status` | último `event.seq` refletido no snapshot |

Campos opcionais são omitidos quando ausentes. Cliente v1.0–v1.3 continua
válido sem `method` e sem `seq`; servidor novo pode preencher os dois.

## Exemplo

```json
{"type":"hello","protocol":{"major":1,"minor":0},"server":{"name":"taluned-win","version":"0.1.0","pid":1234},"capabilities":["playback","library","catalog","lyrics","events"]}
{"type":"hello","protocol":{"major":1,"minor":0},"client":{"name":"talune-client","version":"0.1.0"}}
{"type":"request","id":1,"method":"ping","params":{}}
{"type":"response","id":1,"method":"ping","result":{"pong":true}}
{"type":"event","seq":1,"method":"playback.state","params":{"status":"Playing"}}
```
