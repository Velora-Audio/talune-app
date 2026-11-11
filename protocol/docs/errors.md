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

## Imagem e capa animada (v1.18)

Nenhum código novo. Para `image.get` e, com `video_id` no lugar de `image_id` e
sem `size`, para `video.get`; valor de `settings.set` de `cover.quality` ou
`cover.animated` fora do conjunto também é `invalid_request`:

| Situação | Código |
| --- | --- |
| `image_id` fora de UUID de molde e de ticket; `size` fora da escada | `invalid_request` |
| ticket desconhecido ou expirado; `details.reason = "ticket_expired"` | `not_found` |
| origem sem a imagem | `not_found` |
| limite da origem | `rate_limited` |
| rede, tempo esgotado, 5xx, corpo acima do teto ou tipo inesperado | `internal` |

`message` e `details` nunca carregam a URL de origem nem o token do ticket.

## Capas, biblioteca, coleção e scrobble (v1.19)

Nenhum código novo.

| Situação | Código |
| --- | --- |
| `cache.*` com `scope` desconhecido | `invalid_request` |
| `settings.set` de `cover.cache_budget_mb` fora da escada | `invalid_request` |
| `library.save`/`library.remove` sem sessão, `library.recentsRemove` sem sessão | `unauthorized` |
| `library.save`/`library.remove` com `kind` desconhecido ou `id` vazio; `library.recents*` com limite fora de 1 a 100 ou `item_id` vazio | `invalid_request` |
| `catalog.albumCredits` com `id` vazio; `catalog.video` com `id` vazio | `invalid_request` |
| álbum, vídeo ou origem inexistente | `not_found` |
| `scrobble.complete` com `login_id` sem login pendente | `invalid_request` |
| origem de scrobble sem sessão quando exigida | `unauthorized` |
| limite do provedor de scrobble | `rate_limited` |
| falha de rede ou resposta inesperada do scrobble | `internal`, com retry |

O wire de scrobble nunca carrega chave de API, sessão do usuário, assinatura ou
token. `verification_uri` é a URL pública de autorização.

## Regras

- `message` é curta e sem dado sensível.
- `details` é opcional e nunca contém token ou URL assinada.
- `retryable` orienta o cliente; não garante sucesso.
- Código novo é aditivo.
