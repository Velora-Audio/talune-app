# Versionamento

## 1. Regra

- `major`: quebra compatibilidade.
- `minor`: adiciona campo opcional, método ou capability.
- `patch`: correção sem mudança de wire format.

Major igual é compatível. Minor do servidor pode ser maior que o do cliente.

## 2. O que é aditivo

- Campo opcional em struct.
- Método novo, anunciado em `capabilities`.
- Evento novo.
- Código de erro novo.

## 3. O que é quebra

- Remover campo, método ou evento.
- Mudar tipo de campo.
- Mudar semântica de método existente.
- Tornar campo obrigatório.
- Enum fechado no wire format.

## 4. Capabilities

O servidor anuncia no hello:

```json
{"type":"hello","protocol":{"major":1,"minor":1},"server":{"name":"taluned-win","version":"0.1.0"},"capabilities":["playback","library","catalog","lyrics","events","auth","auth.device"]}
```

O cliente usa a lista para decidir o que mostrar. Método ausente devolve
`unsupported_method`; capability ausente devolve `unsupported_capability`.

## 5. Depreciação

1. Marcar na spec.
2. Manter por um minor completo.
3. Remover só no próximo major.
