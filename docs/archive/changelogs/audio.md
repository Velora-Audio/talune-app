# Changelog

Todas as mudanças relevantes deste repositório.

Formato: [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/).
Versionamento: [SemVer](https://semver.org/lang/pt-BR/).

## [1.1.0] - 2026-11-14

Tag `v1.1.0` (o dono cria).

### Added

- Saída compartilhada segue o padrão do sistema: `DeviceSelection`
  (`None`/vazio/`"default"` = padrão), `decide()` (modo + seleção + evento →
  `Stay`/`ReopenDefault`/`ReportError`), `DefaultWatcher`
  (`IMMNotificationClient` via `wasapi`: `OnDefaultDeviceChanged` render
  console/multimídia e `OnDeviceRemoved`) e
  `WasapiOutput::reopen_shared_default` (reabre no novo padrão preservando o
  contador de frames e devolvendo `Fallback` `DeviceNotFound`). Exclusivo
  mantém o erro atual. O composition root (no `talune-client`) consome
  `decide()`, o watcher e a reabertura; `device.select` com `device: null` já
  seleciona o padrão sem fallback.

### Fixed

- Escrita no compartilhado reabre sozinha no padrão do sistema quando o
  dispositivo some no meio da reprodução (`Disconnected`/`NotFound`):
  `write_recovery()` com uma nova tentativa após `reopen_shared_default`,
  preservando os frames e sem erro para o player; exclusivo e erro de outro
  tipo seguem como erro.

## [1.0.0] - 2026-11-11

Primeira release 1.0 do produto; tag `v1.0.0` (o dono cria).

### Fixed

- Exclusivo recusado (`Busy`, `FormatUnsupported`) cai para shared com
  `Fallback` declarado (`DeviceBusy`, `FormatUnsupported`) em vez de erro
  seco; falha dura (`NotFound`, `Disconnected`) continua como erro.
- Exclusivo tenta polling antes de evento. O driver USB de áudio padrão do
  Windows engasga em exclusivo com evento (`wasapi` 0.26.0,
  `src/api.rs:1219-1220`) e o polling não tem esse defeito
  (`src/api.rs:1228`). Medido a 48 kHz e container 32/24, no mesmo período de
  200.000 hns: evento entrega buffer de 960 frames (20 ms) e polling entrega
  4096 frames (85 ms).
- Exclusivo só chama `Start` com o buffer do dispositivo cheio. Antes, com
  blocos de 512 frames, o `Start` saía com 512 de 4096 na fila e a margem real
  era de 10,6 ms, não de 85 ms; a fila nunca se recuperava. Medido depois da
  mudança: 4096 de 4096 no `Start` e mínimo de 4032 durante a reprodução. O
  shared segue partindo na primeira entrega.
- `drain()` não usa `GetCurrentPadding` quando ele não é legível. Em exclusivo
  com evento o padding devolve sempre o buffer inteiro, então o laço antigo
  nunca saía e o dreno gastava os 2 s de `DRAIN_TIMEOUT` com o dispositivo
  relendo o último período. Medido: 2019–2039 ms antes, 86 ms depois.
- Exclusivo em polling com espera fixa de 5 ms por escrita após o `Start`
  morria de fome a 192 kHz: 512 frames valem 2,6 ms, então cada escrita dormia
  mais do que entregava. A escrita agora consulta o espaço antes de esperar,
  só espera com o buffer cheio e a espera segue a taxa (256 frames, 1–5 ms);
  o buffer de polling passou de 4 para 16 períodos, como no exemplo
  `playnoise_exclusive_poll` do `wasapi` 0.26.0.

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
