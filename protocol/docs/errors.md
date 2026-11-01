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
| `device_disconnected` | device de saída desconectado e sem recuperação | sim |
| `device_busy` | modo exclusivo recusado ou device ocupado por outro processo | sim, após o outro app liberar o device |
| `device_not_found` | device inexistente | não |
| `format_unsupported` | formato não suportado pelo device | não |
| `decode_failed` | falha ao decodificar a faixa | não |
| `rate_limited` | limite do serviço | sim, com backoff |
| `internal` | falha inesperada | sim |

## Catálogo (v1.6)

Nenhum código novo. Para `catalog.*`:

| Situação | Código |
| --- | --- |
| sessão exigida (sem `catalog.guest`, playlist pessoal, cursor de seção pessoal) | `unauthorized` |
| entidade inexistente, removida ou bloqueada na região | `not_found` |
| `cursor` desconhecido, expirado ou corrompido; `limit` fora de 1 a 100; `id` vazio | `invalid_request` |
| limite do serviço; `details.retry_after_seconds` opcional | `rate_limited` |

## Regras

- `message` é curta e sem dado sensível.
- `details` é opcional e nunca contém token ou URL assinada.
- `retryable` orienta o cliente; não garante sucesso.
- Código novo é aditivo.
