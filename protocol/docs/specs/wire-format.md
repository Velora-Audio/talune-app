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

## Exemplo

```json
{"type":"hello","protocol":{"major":1,"minor":0},"server":{"name":"taluned-win","version":"0.1.0","pid":1234},"capabilities":["playback","library","catalog","lyrics","events"]}
{"type":"hello","protocol":{"major":1,"minor":0},"client":{"name":"talune-windows","version":"0.1.0"}}
{"type":"request","id":1,"method":"ping","params":{}}
{"type":"response","id":1,"result":{"pong":true}}
{"type":"event","method":"playback.state","params":{"status":"Playing"}}
```
