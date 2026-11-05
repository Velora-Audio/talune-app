# Status

Data: 2026-11-04. Fase: Onda 2A concluída e Onda 2C concluída; áudio nativo
migrado e lado servidor da sessão do pipe implementado. O daemon ainda não foi
remontado. O produto tem um cliente só, Svelte 5 sobre Tauri 2, nos cinco
alvos; este repo entrega o áudio nativo que ele consome, e o composition root
fica no `talune-client`.

## Feito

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
- 67 testes executados: 60 no workspace Windows (3 ignorados, as sondas de
  hardware) e 7 no workspace Apple (os 7 do Apple rodam em Windows porque
  cobrem só `format.rs`). Os 6 de `coreaudio.rs` exigem macOS e não entram
  nessa contagem.
- `tokio/macros` habilitado no workspace. O crate voltou a compilar fora de
  `cargo test` e `cargo build --release` entrou no gate.
- CI com jobs Windows, macOS e check cruzado dos alvos aarch64.
- Porta local `DomainHandler` no servidor de sessão: método fora de
  `session.*` vai ao handler do composition root; sem handler, `NullHandler`
  mantém `unsupported_method`.

## Procedência

O código migrou de `talune-windows/engine` e `talune-apple/native`, hoje
arquivados. A tabela de migração de `docs/route.md` registra cada arquivo de
origem. Essa referência serve ao `diff -r` de conferência e à validação do
CoreAudio em macOS, que ainda não rodou.

## Gate

Executado em Windows, toolchain instalada `stable-x86_64-pc-windows-gnu`:

```text
cargo fmt --all --check                    ok
cargo build --release                      ok
cargo clippy --all-targets -- -D warnings  ok
cargo test                                 ok, 67 testes (3 ignorados, as sondas)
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

- **Daemon**: o binário `taluned-win` vive no `talune-client/engine` (package
  próprio, sem `tauri-build`). Este repo expõe `serve()` e a porta
  `DomainHandler`; quem cria o pipe, aceita a conexão e injeta o despacho é o
  composition root no cliente.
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
