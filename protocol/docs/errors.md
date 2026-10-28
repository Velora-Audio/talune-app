# Erros

Erro é dado, não stack trace.

```json
{"type":"response","id":8,"error":{"code":"unsupported_method","message":"método não suportado","retryable":false}}
```

## Códigos

| Código | Quando | Retry |
| --- | --- | --- |
| `invalid_message` | JSON inválido ou tipo desconhecido | não |
| `invalid_request` | campo obrigatório ausente | não |
| `unsupported_method` | método não implementado | não |
| `unsupported_capability` | capability ausente | não |
| `unauthorized` | token ausente, expirado ou inválido | sim, após login |
| `not_found` | entidade inexistente | não |
| `queue_empty` | comando de fila sem faixa | não |
| `playback_failed` | falha de download, decode ou device | sim |
| `rate_limited` | limite do serviço | sim, com backoff |
| `internal` | falha inesperada | sim |

## Regras

- `message` é curta e sem dado sensível.
- `details` é opcional e nunca contém token ou URL assinada.
- `retryable` orienta o cliente; não garante sucesso.
- Código novo é aditivo.
