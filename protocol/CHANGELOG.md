# Changelog

Todas as mudanças relevantes deste repositório.

Formato: [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/).
Versionamento: [SemVer](https://semver.org/lang/pt-BR/).

## [Unreleased]

### Added

- `scripts/validate_fixtures.py`: validação recursiva de `fixtures/**/*.json` no CI.
- Fixture de `playback.denied` com `reason` desconhecido.
- Auditoria em `docs/specs/2026-10-31-protocol-audit.md`; plano v1.4 com gate
  do `fake`, `required` por def e semântica de `seq` corrigidos.

- Contrato v1.3: campo opcional `buffering` em `playback.state` e no snapshot de `status`, com fixture própria; sem evento `playback.buffering`.

- Contrato v1.2: método `auth.status`, evento `playback.denied`, defs de schema e fixtures.

- `payloads::Quality` com ordem, `as_str`, `parse` e `min`, cobrindo
  `LOW`, `HIGH`, `LOSSLESS` e `HI_RES_LOSSLESS` (aceita alias `HI_RES`).
- `payloads::DenialReason`, `payloads::PlaybackDenial` e `payloads::AuthState`
  para reportar recusa de playback e estado de sessão sem expor credencial.

- Constantes e documentação de `exclusive.set`, `cache.stats`, `cache.prune` e
  `cache.clear`.
- Parâmetros de `play`: `autoplay`, `exclusive`, `start_seconds` e `max_seconds`.
- `PROTOCOL_MINOR` 1 (v1.1), aditivo.
- Payloads tipados no módulo `payloads`, com `Event::with_payload` e `Event::payload`.
- Constantes `playback_states`, `output_modes` e `repeat_modes`.
- Eventos `output.fallback`, `device.lost` e `device.recovered`.
- Códigos de erro `device_disconnected`, `device_busy`, `device_not_found`, `format_unsupported` e `decode_failed`.
- Campos opcionais `device_id` e `mode` em `track.started`; `device_id`, `mode` e `fallback_reason` em `status`.
- Fixtures de `track.started`, `output.fallback`, `device.lost`, `device.recovered` e resposta de erro de device.
- Schema valida `params` de `track.started`, `output.fallback`, `device.lost` e `device.recovered`.

### Fixed

- `Quality` e `DenialReason` aceitam códigos desconhecidos no wire (string
  extensível + parse leniente); schema sem `enum` fechado.
- Schema exige `status` em `playback.state`, igual ao Rust.
- CI valida fixtures de subdiretórios (`fixtures/**/*.json`).
- `response` com `result: null` deixa de ser tratada como resposta sem resultado.
- Fixtures validados contra o JSON Schema no CI.
- `$id` do schema e nome do daemon (`taluned-win`) nos exemplos.

## [0.1.0] - 2026-10-27

### Added

- Envelope, schema, fixtures e testes de contrato.
