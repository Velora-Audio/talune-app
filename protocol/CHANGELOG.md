# Changelog

Todas as mudanças relevantes deste repositório.

Formato: [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/).
Versionamento: [SemVer](https://semver.org/lang/pt-BR/).

## [Unreleased]

## [1.5.0] - 2026-10-31

### Added

- Métodos aditivos `auth.login` (device flow, `flow` opcional) e `auth.logout`,
  com fixtures de request e response.
- Evento `auth.changed` (`pending`, `logged_in`, `logged_out`, `failed`), com
  fixtures por estado.
- Capabilities `auth` e `auth.device` no hello.
- `AuthState.pending` opcional.
- Payloads `AuthChallenge`, `AuthChanged` e `AuthLoginParams`; módulos
  `auth_flows`, `auth_states` e `auth_failures`.
- `FakeDaemon` com `auth.status`, `auth.login`, `auth.logout`,
  `complete_login` e `fail_login`.
- Fixtures de compatibilidade v1.4 em `fixtures/compat/v1_4/`.
- `docs/specs/2026-10-31-auth-device-flow.md`.

### Changed

- `docs/architecture.md`, `transport-ipc.md` e `transport-ffi.md`: macOS usa FFI
  com o core embutido; Unix socket vale só para Linux.
- Crate `0.3.0`; `PROTOCOL_MINOR` = 5.
- Cobertura: 29 métodos e 12 eventos.

## [1.4.0] - 2026-10-31

### Added

- `response.method` opcional: o servidor ecoa o método e o cliente continua
  correlacionando por `id`; response sem `method` segue válida.
- `event.seq` e `status.seq` opcionais, monotônicos por conexão e sem semântica
  de lacuna.
- Métodos aditivos `volume.set` e `previous`, com fixtures. O engine ainda
  responde `unsupported_method` até implementar.
- Fixtures de request e response para os 27 métodos em `fixtures/requests/` e
  `fixtures/responses/`.
- Fixtures dos 11 eventos em `fixtures/events/`, com `seq`.
- Fixtures de compatibilidade v1.0, v1.1, v1.2 e v1.3 em `fixtures/compat/`.
- Schema valida `params` por método e `result` por `method`; `method` ausente
  em response continua válido.
- `FakeDaemon` em `src/fake.rs` e feature `fake`, com testes de integração.
- Teste de cobertura de métodos, eventos e roundtrip de toda a árvore de
  fixtures.
- `docs/adr/0002-ffi-type-ownership.md`: `talune-ffi` é dono dos DTOs e do
  UniFFI; o protocolo é dono do wire e dos fixtures.
- Crate `0.2.0`.

### Changed

- `Quality::Unknown` ordena abaixo dos degraus conhecidos, não sobe o teto e
  não é selecionado automaticamente; `min` ignora desconhecido e `highest`
  escolhe só degrau conhecido.
- Cobertura de testes: 7 unitários, 35 de contrato, 4 de cobertura e 7 de fake.

### Fixed

- `Quality` e `DenialReason` aceitam códigos desconhecidos no wire.
- Schema exige `status` em `playback.state`.
- `response` com `result: null` não é mais tratada como resposta sem resultado.
- CI valida fixtures de subdiretórios e roda a feature `fake`.

## [1.3.0] - 2026-10-30

### Added

- Campo opcional `buffering` em `playback.state` e no snapshot de `status`,
  com fixture própria. Não existe evento `playback.buffering`.

## [1.2.0] - 2026-10-30

### Added

- Método `auth.status` e evento `playback.denied`, com defs de schema e
  fixtures.
- `payloads::Quality` com ordem, `as_str`, `parse` e `min`, cobrindo `LOW`,
  `HIGH`, `LOSSLESS` e `HI_RES_LOSSLESS` (aceita alias `HI_RES`).
- `payloads::DenialReason`, `payloads::PlaybackDenial` e `payloads::AuthState`.

## [1.1.0] - 2026-10-29

### Added

- Constantes e documentação de `exclusive.set`, `cache.stats`, `cache.prune` e
  `cache.clear`.
- Parâmetros de `play`: `autoplay`, `exclusive`, `start_seconds` e
  `max_seconds`.
- Payloads tipados no módulo `payloads`, com `Event::with_payload` e
  `Event::payload`.
- Constantes `playback_states`, `output_modes` e `repeat_modes`.
- Eventos `output.fallback`, `device.lost` e `device.recovered`.
- Códigos de erro `device_disconnected`, `device_busy`, `device_not_found`,
  `format_unsupported` e `decode_failed`.
- Campos opcionais `device_id` e `mode` em `track.started`; `device_id`, `mode`
  e `fallback_reason` em `status`.
- Fixtures de `track.started`, `output.fallback`, `device.lost`,
  `device.recovered` e resposta de erro de device.

## [0.1.0] - 2026-10-27

### Added

- Envelope, schema, fixtures e testes de contrato.
