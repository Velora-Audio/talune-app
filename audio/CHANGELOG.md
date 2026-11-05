# Changelog

Todas as mudanças relevantes deste repositório.

Formato: [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/).
Versionamento: [SemVer](https://semver.org/lang/pt-BR/).

## [Unreleased]

### Fixed

- Exclusivo recusado (`Busy`, `FormatUnsupported`) cai para shared com
  `Fallback` declarado (`DeviceBusy`, `FormatUnsupported`) em vez de erro
  seco; falha dura (`NotFound`, `Disconnected`) continua como erro.

### Added

- `talune-audio-secret-apple` com cofre Keychain e mesma API do cofre DPAPI
  (`Secret`, `SecretError`, `SecretResult`, `SecretStore`, `SecretVault` com
  thread dedicada). Gate macOS pendente de runner.
- Porta local `DomainHandler` no servidor de sessão com `NullHandler` padrão.
- Negociação exclusiva com container alterno de 24 bits e sonda
  `probe_exclusive_formats` dos layouts aceitos em modo exclusivo.
- Tradução de container 24/24 para 32/24 no `write` exclusivo, com `format()`
  reportando o layout decodificado e par não conversível recusado com
  `FormatUnsupported`.

## [0.1.0] - 2026-11-04

### Added

- Repositório criado a partir de `talune-windows/engine` e
  `talune-apple/native`, hoje arquivados. Duas árvores Cargo: a raiz Windows e
  `apple/`.
- `talune-audio-interface` com `PcmFormat`, `DeviceInfo`, `OutputMode`,
  `Fallback`, `FallbackReason`, `OutputError`, `Output` e `OutputFactory`.
- `talune-audio-sidecar` com WASAPI shared/exclusive, seleção de dispositivo,
  bit-perfect, SID do usuário, DACL e primeira instância do named pipe.
- Servidor de sessão do named pipe com `Hello`, `session.open`,
  `session.subscribe`, `session.resync`, `session.close`, `session.shutdown`,
  snapshot na abertura, `seq` contínuo e barreira entre snapshot e evento
  incremental.
- `talune-audio-secret` com DPAPI, escrita atômica, `Secret` sem `Debug`,
  `SecretError` opaco e `SecretVault` em thread dedicada.
- `talune-audio-apple` com CoreAudio shared/hog, listener de device,
  negociação de formato físico e bit-perfect.
- Gate com `cargo fmt`, `cargo build --release`, `cargo clippy`, `cargo test`
  e `cargo check` para `aarch64-apple-darwin`, `aarch64-apple-ios` e
  `aarch64-linux-android`.
- CI com jobs Windows, macOS e check cruzado dos alvos aarch64.
- 46 testes executados e 1 ignorado: 39 no workspace Windows e 7 no workspace Apple. Os 7
  do Apple rodam em Windows porque cobrem `format.rs`; os 6 de `coreaudio.rs`
  exigem macOS.

### Notas

- O binário `taluned-win`, o composition root e o despacho de domínio não
  moram neste repo. O composition root fica no `talune-client`; o despacho
  portátil fica em `talune-core/crates/talune-engine-dispatch`.
- O servidor de sessão responde `unsupported_method` a métodos fora de `ping`
  e `session.*`. O comportamento é deliberado e o cliente depende dele.
- Nenhum crate depende de `talune-protocol` ou `talune-core`.
- O CoreAudio ainda não foi compilado em macOS e o binário `taluned-win` ainda
  não existe. Não há tag `vX.Y.Z`.
