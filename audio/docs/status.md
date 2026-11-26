# Status

Data: 2026-11-26. Fase: monorepo; áudio `1.1.0`, workspace único. O áudio
nativo está em `audio/`, o composition root em `client/` e o transporte em
`core/crates/talune-engine-pipe`. Linux é a fase 7. As entradas abaixo são o
histórico da migração.

## Feito

- Fase 7.1: backend Linux em `linux/` (`talune-audio-linux`) com ALSA via
  PipeWire/WirePlumber no shared e `hw` no exclusivo; 4 testes + smoke test
  ignorado que abriu o `default` do PipeWire e escreveu silêncio.
- Fase 7.2: servidor de sessão em `session/` (`talune-audio-session`) e
  `UnixConnector` no `talune-engine-pipe`; 31 testes do servidor e teste real
  de conexão Unix.
- Fase 7.4: shell Linux em `client/src-tauri` usando `UnixConnector`, spawn do `taluned-win` irmão e encaminhamento de eventos; `clippy`/184 testes do client verdes.
- Fase 7.3: root Linux em `client/engine/src/linux.rs` com Unix socket
  `$XDG_RUNTIME_DIR/talune-<uid>.sock` (0600), `LinuxFactory` e cofre Secret
  Service em `linux/secret/`; smoke real do `Hello` e roundtrip real do cofre
  passaram. Falta ligar o shell Linux e empacotar.
- Repositório criado com branch `develop` e workspace Cargo na raiz.
- `talune-audio-interface` com `PcmFormat`, `DeviceInfo`, `OutputMode`,
  `Fallback`, `FallbackReason`, `OutputError`, `Output` e `OutputFactory`.
- `talune-audio-sidecar` com WASAPI shared/exclusive, seleção de dispositivo,
  bit-perfect, SID do usuário, DACL e criação do named pipe. O exclusivo tenta
  o layout decodificado primeiro e, para 24 bits válidos, o container alterno
  (24 em 32 e 32 em 24); quando o container alterno vence, o `write` traduz
  24/24 para 32/24 e de volta sem tocar nos bits válidos, e `format()` segue
  reportando o layout decodificado; `probe_exclusive_formats` lista os layouts
  que o dispositivo aceita em modo exclusivo.
- `talune-audio-sidecar` com queda do exclusivo para o shared com fallback
  declarado (`DeviceBusy` ou `FormatUnsupported`) quando o dispositivo recusa
  o exclusivo; falha dura (`NotFound`, `Disconnected`) continua como erro.
- `talune-audio-sidecar` com a saída compartilhada seguindo o padrão do
  sistema (`windows/sidecar/src/default.rs`): seleção normalizada
  (`None`/vazio/`"default"` = padrão do sistema), decisão pura
  (`decide()`: modo + seleção + evento → `Stay`/`ReopenDefault`/`ReportError`),
  `DefaultWatcher` com `IMMNotificationClient` do `wasapi`
  (`OnDefaultDeviceChanged` render console/multimídia e `OnDeviceRemoved`) e
  `WasapiOutput::reopen_shared_default` (reabre no padrão atual com `Fallback`
  `DeviceNotFound` declarado e preserva o contador de frames; exclusivo segue
  reportando erro). Sem dependência nova.
- `talune-audio-sidecar` com o exclusivo abrindo por polling antes de evento.
  A crate `wasapi` 0.26.0 documenta, em `src/api.rs:1219-1220`, que o driver
  USB de áudio padrão do Windows engasga em exclusivo com evento, e em
  `src/api.rs:1228` que o polling exclusivo não tem esse defeito. Medido no
  dispositivo padrão desta máquina, a 48 kHz e container 32/24: evento entrega
  buffer de 960 frames (20 ms) e polling entrega 4096 frames (85 ms) no mesmo
  período de 200.000 hns.
- `talune-audio-sidecar` com prefill do buffer do dispositivo antes do `Start`
  no exclusivo. Antes, com blocos de 512 frames, o `Start` saía com 512 de
  4096 frames na fila e a fila nunca se recuperava: a margem real era de
  10,6 ms, não de 85 ms. Agora o `Start` sai com o buffer cheio e a margem
  medida é de 4032 frames. O shared segue partindo na primeira entrega.
- `talune-audio-sidecar` com dreno sem `GetCurrentPadding` quando ele não é
  legível. Em exclusivo com evento o padding devolve sempre o buffer inteiro
  (medido: 960 com a fila esgotada e buffer de 960), então o laço antigo nunca
  saía e o `drain()` gastava os 2 s de `DRAIN_TIMEOUT` com o dispositivo
  relendo o último período. Medido depois da mudança: 86 ms.
- `talune-audio-sidecar` com o exclusivo em polling com buffer de dezesseis
  períodos e espera dimensionada pela taxa (256 frames, 1–5 ms). O exemplo
  `playnoise_exclusive_poll` do `wasapi` 0.26.0 usa 16 períodos de buffer e
  dorme metade do buffer por vez; o lado de cá dormia 5 ms fixos em cada
  escrita após o `Start`. A 192 kHz, 512 frames valem 2,6 ms, então cada
  escrita dormia mais do que entregava e a fila esvaziava. Agora a escrita
  consulta o espaço antes de esperar e só espera quando o buffer está cheio,
  com nova consulta após a espera. A 48 kHz a espera segue em 5 ms.
- `talune-audio-sidecar::session` com negociação de capacidades por família e
  versão, `Hello` do servidor, `session.open`, `session.subscribe`,
  `session.resync`, `session.close`, `session.shutdown` e `ping`; snapshot
  completo na resposta de abertura, `seq` contínuo e barreira entre snapshot e
  evento incremental.
- `talune-audio-secret` com DPAPI, escrita atômica, `Secret` sem `Debug`,
  `SecretError` opaco e `SecretVault` em thread dedicada.
- `talune-audio-apple` com CoreAudio shared/hog, listener de device,
  negociação de formato físico e bit-perfect.
- `talune-audio-secret-apple` com Keychain (`Secret` sem `Debug`,
  `SecretError` opaco e `SecretVault` em thread dedicada), mesma API do cofre
  DPAPI para o root consumir igual nos dois alvos. Código e 5 testes só
  compilam em macOS (`security-framework`); neste Windows o crate compila vazio
  e o gate Apple desta crate está pendente de runner macOS.
- 86 testes executados: 79 no workspace Windows (4 ignorados, as sondas de
  hardware) e 7 no workspace Apple (os 7 do Apple rodam em Windows porque
  cobrem só `format.rs`). Os 6 de `coreaudio.rs` exigem macOS e não entram
  nessa contagem. Os 11 de `sidecar/src/default.rs` cobrem a decisão pura
  (modo + seleção + evento), `write_recovery()` e o registro do watcher, sem
  hardware.
- `tokio/macros` habilitado no workspace. O crate voltou a compilar fora de
  `cargo test` e `cargo build --release` entrou no gate.
- CI com jobs Windows, macOS e check cruzado dos alvos aarch64.
- Porta local `DomainHandler` no servidor de sessão: método fora de
  `session.*` vai ao handler do composition root; sem handler, `NullHandler`
  mantém `unsupported_method`.

## Procedência

O código migrou de `talune-windows/engine` e `talune-apple/native`, hoje
aposentados e fora do workspace. A tabela de migração de `docs/route.md`
registra cada arquivo de origem. Essa referência serve ao `diff -r` de
conferência e à validação do CoreAudio em macOS, que ainda não rodou.

## Gate

Executado em Windows, toolchain instalada `stable-x86_64-pc-windows-gnu`:

```text
cargo fmt --all --check                    ok
cargo build --release                      ok
cargo clippy --all-targets -- -D warnings  ok
cargo test                                 ok, 79 testes (4 ignorados, as sondas)
cargo check --target aarch64-apple-darwin  ok
cargo check --target aarch64-apple-ios     ok
cargo check --target aarch64-linux-android ok
cargo check --target x86_64-apple-darwin   não verificado, std do alvo ausente
```

`cargo build --release` entrou no gate porque o gate antigo passava com o crate
quebrado: `--all-targets` e `cargo test` compilam as dev-dependencies, que
unificam `tokio/macros` e escondem a feature faltante no crate publicado. O
build de release compila só dependência normal, como um consumidor.

No workspace `apple/`:

```text
cargo fmt --all --check                    ok
cargo build --release                      ok
cargo clippy --all-targets -- -D warnings  ok
cargo test                                 ok, 7 testes
```

O módulo `coreaudio` não é compilado em Windows. O gate real do CoreAudio exige
macOS e ainda não foi executado nesta máquina.

O crate `talune-audio-secret-apple` compila vazio em Windows (módulo Keychain
gated a `target_os = "macos"`): `cargo check` e `cargo test` passam aqui sem
tocar `security-framework`, com 0 testes do cofre. Os 5 testes do Keychain
(round-trip, sanitização de conta, thread dedicada, erro opaco e
ausente/idempotente) só rodam em macOS. Gate Apple desta crate pendente de
runner macOS: `cd apple` + `cargo fmt --all --check`, `cargo build --release`,
`cargo clippy --all-targets -- -D warnings`, `cargo test`.

## Bloqueios

- **Daemon**: o binário `taluned-win` vive no `client/engine` (package
  próprio, sem `tauri-build`). Este repo expõe `serve()` e a porta
  `DomainHandler`; quem cria o pipe, aceita a conexão e injeta o despacho é o
  composition root no cliente.
- **Reabertura no padrão**: `decide()`, `DefaultWatcher`,
  `write_recovery()` e `reopen_shared_default` estão prontos neste repo. O
  `write` do compartilhado já reabre sozinho no padrão quando a escrita
  falha com `Disconnected`/`NotFound`, sem erro para o player. O laço que
  observa o watcher e chama `decide()` para `DefaultChanged`/`DeviceGone`
  mora no composition root no `talune-client` (fora deste repo). O cliente
  também precisa oferecer "padrão do sistema" enviando `device.select` com
  `device: null`.
- **Domínio no pipe**: sem handler plugado, o servidor responde
  `unsupported_method` fora de `ping` e `session.*` (`NullHandler`). Com o
  handler do root, os métodos vão ao dispatch. O servidor continua sem
  interpretar domínio.
- **Adapter**: `talune-player::Output` ainda não envolve
  `talune-audio-interface`; sem ele, o player não usa esta saída.
- **Apple**: CoreAudio não foi compilado em macOS após a migração de imports.
- **Keychain**: crate `talune-audio-secret-apple` criado com paridade DPAPI,
  mas o gate em macOS (`security-framework`, 5 testes) ainda não rodou. Em
  Windows o crate compila vazio por gating de alvo.

## Pendências

1. Validar o exclusivo 24/192 no DAC USB do dono com
   `cargo test probe_lists_exclusive_layouts_on_hardware -- --ignored --nocapture`:
   a lista medida decide se o aparelho aceita 192k em algum container ou se o
   limite é do aparelho. Medido nesta máquina (dispositivo padrão, sem o DAC):
   44100 e 48000 em 16/16 e 32/24; nada em 24/24, 32/32 ou acima de 48k.
   Completam o roteiro no DAC:
   `exclusive_second_open_reports_busy_and_drop_releases_the_device`
   (arbitragem do exclusivo e liberação no `drop`) e
   `shared_192k_silence_write_advances_played_frames` (escrita 192k no shared
   avança `played_frames`). Se o segundo `open` exclusivo não voltar `Busy`
   com o primeiro vivo, ou se o `drop` não liberar, há vazamento de stream
   fora deste crate (composition root no `talune-client`).
2. Escrever o composition root `taluned-win` no `talune-client` sobre
   `create_pipe` e `session::serve`; ele injeta o despacho de
   `talune-engine-dispatch`.
3. Implementar o adapter de `Output`/`OutputFactory` para o player.
4. Portar o adapter para o CoreAudio.
5. Rodar `cargo fmt`, `clippy`, `build --release` e `test` do workspace
   `apple/` em macOS, incluindo os 5 testes do Keychain em
   `apple/secret/src/store.rs`.
6. O dono cria a primeira tag `vX.Y.Z`, com entrada `[X.Y.Z]` no
   `CHANGELOG.md`, quando o sidecar voltar a tocar áudio.

## Regras de segurança

- `Secret` não implementa `Debug`, `Display` nem `Clone`.
- `SecretError` não carrega caminho, motivo de SO nem conteúdo do cofre.
- Toda operação de cofre passa pela thread do `SecretVault`.
- Nenhum token, JWT, `device_code` ou URL assinada em código, log ou doc.
