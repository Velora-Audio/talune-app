# Roadmap do Protocolo

## Fase 1 — Congelar v1 (feita na v1.4)

- Envelope, métodos e eventos.
- Schema e fixtures por método e evento.
- Testes de conformidade e compatibilidade.
- Cliente fake em Rust.
- Changelog.

## Fase 2 — Adoção e bindings

- Adoção de `response.method`, `event.seq` e `status.seq` no engine e no core.
- Implementação de `volume.set`, `previous`, `auth.status` e settings no engine.
- `talune-ffi` dono dos DTOs Swift/Kotlin; UniFFI gerado dele.
- Matriz de compatibilidade core x app contra os mesmos fixtures.

## Fase 3 — Governança

- Regra de depreciação.
- Revisão obrigatória para major.
- Release assinada e checksum.
