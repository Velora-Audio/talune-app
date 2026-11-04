# Roadmap do Protocolo

## Fase 1 — Congelar v1 (feita na v1.4)

- Envelope, métodos e eventos.
- Schema e fixtures por método e evento.
- Testes de conformidade e compatibilidade.
- Cliente fake em Rust.
- Changelog.

## Fase 2 — Consumo e cliente

- Adoção de `response.method`, `event.seq` e `status.seq` no despacho e no root.
- Implementação de `volume.set`, `previous`, `auth.status` e settings no
  despacho e no root.
- `talune-engine-dispatch` portátil no core, injetado pelo composition root do
  `talune-client`; sem FFI e sem UniFFI.
- Matriz de compatibilidade core x cliente contra os mesmos fixtures.

## Fase 3 — Governança

- Regra de depreciação.
- Revisão obrigatória para major.
- Release assinada e checksum.
