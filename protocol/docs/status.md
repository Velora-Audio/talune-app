# Status do Protocolo

Data: 2026-10-31.

## Feito

- Envelope v1 em Rust e schema JSON v1.
- Protocolo v1.5 (`PROTOCOL_MINOR` = 5, crate 0.3.0), aditivo. Entrou o device
  flow: `auth.login`, `auth.logout`, evento `auth.changed` e capabilities
  `auth` e `auth.device`, com `FakeDaemon` e fixtures. 29 métodos e 12 eventos.
- `response.method` opcional; `event.seq` e `status.seq` opcionais.
- 27 métodos com request e response fixture: os 25 da v1.3 mais `volume.set` e
  `previous`.
- 11 eventos com fixture em `fixtures/events/`.
- Schema valida request por método e response pelo `method`, sem tornar
  `method` obrigatório.
- Compatibilidade v1.0–v1.3: fixtures em `fixtures/compat/` e campos antigos
  continuam parseando.
- `FakeDaemon` em `src/fake.rs`, feature `fake`, com testes de integração.
- Validação recursiva de `fixtures/**/*.json` no CI via
  `scripts/validate_fixtures.py`.
- `Quality::Unknown` fora do teto e da seleção automática; ordem, `min` e
  `highest` documentados.
- Códigos de qualidade e negação abertos no wire; valor desconhecido é
  preservado.
- Payloads tipados no módulo `payloads`; eventos de device e negação de
  playback.
- 50 definições no schema; 90 fixtures.
- Testes: 7 unitários + 35 de contrato + 4 de cobertura; 7 de fake com
  `--features fake`. Total 46 sem feature e 53 com feature.
- CI em Ubuntu e Windows: fmt, clippy, test, test-fake, clippy-fake e schema.
- Merge de `feat/protocol-v1.4-community` na `main` e push para `origin/main`
  em 2026-10-31; tag `v1.4.0` pendente de review.

## Não feito

- Implementação de `auth.login`, `auth.logout` e `auth.status` no core e no
  engine; o core precisa separar o `login_device` em iniciar e concluir.
- Fluxo `auth.external` (redirect) e métodos de catálogo do usuário.
- Implementação de `settings.get`, `settings.set`, `volume.set`
  e `previous` no engine Windows.
- Adoção de `status.seq` no engine; `response.method` e `event.seq` já são
  emitidos pelo daemon.
- Teste de framing de 8 MiB no protocolo (fica no engine).
- Tipos UniFFI e bindings Swift/Kotlin. Dono dos tipos em
  [ADR 0002](adr/0002-ffi-type-ownership.md).
- Matriz automatizada de compatibilidade core x app.

## Pendências

- Implementar no engine os métodos aditivos e `status.seq`; `response.method` e
  `event.seq` já são emitidos.
- Tag `v1.5.0` pendente de review e merge.
- Fiar a validação de `status`/`auth.status` ao engine real.
- Adicionar testes de conformidade do core contra `FakeDaemon`.
