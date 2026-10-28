# Changelog

Todas as mudanças relevantes deste repositório.

Formato: [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/).
Versionamento: [SemVer](https://semver.org/lang/pt-BR/).

## [Unreleased]

### Added

- Constantes e documentação de `exclusive.set`, `cache.stats`, `cache.prune` e
  `cache.clear`.
- Parâmetros de `play`: `autoplay`, `exclusive`, `start_seconds` e `max_seconds`.

### Fixed

- `response` com `result: null` deixa de ser tratada como resposta sem resultado.
- Fixtures validados contra o JSON Schema no CI.
- `$id` do schema e nome do daemon (`taluned-win`) nos exemplos.

## [0.1.0] - 2026-10-27

### Added

- Envelope, schema, fixtures e testes de contrato.
