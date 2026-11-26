# Talune Audio

Área `audio/` do monorepo. Contém só o que toca API de sistema operacional:
saída WASAPI, servidor de named pipe com a sessão do engine, cofre DPAPI e
saída CoreAudio. Não contém domínio, cliente de transporte, contrato nem UI.

## Escopo

| Domínio | Responsabilidade |
| --- | --- |
| Windows | WASAPI shared/exclusive, seleção de dispositivo, bit-perfect |
| Windows | Named pipe por SID do usuário, com DACL e primeira instância exclusiva |
| Windows | Servidor de sessão do pipe: `Hello`, snapshot, `seq`, assinatura e encerramento |
| Windows | DPAPI, escrita atômica do cofre e worker dedicado |
| Apple | CoreAudio shared/hog, negociação de formato físico e bit-perfect |

Fora do escopo: catálogo, auth, biblioteca, fila, decode, normalização de
`trackResult`/`lyricsResult`, UI, janela, empacotamento, cliente do named pipe,
supervisão de processo e o conteúdo do snapshot.

## Crates

```
interface/          portas de saída e tipos de áudio
linux/              saída ALSA: PipeWire/WirePlumber no shared, hw no exclusivo
linux/secret/       cofre Secret Service (libsecret/DBus)
session/            servidor de sessão portátil (named pipe e Unix socket)
windows/sidecar/    saída WASAPI, primitivas do named pipe e servidor de sessão
windows/secret/     cofre DPAPI, segredo e worker dedicado
apple/apple-audio/  saída CoreAudio
```

Um workspace Cargo único na raiz do monorepo. `interface`, `windows/sidecar` e
`windows/secret` compilam em qualquer host; `apple/apple-audio` e
`apple/secret` usam dependências `cfg(target_os = "macos")` e não exigem um
workspace separado.

## Fronteiras

- Nenhum crate conhece `protocol/` nem `core/`.
- `interface/` define a porta local de saída. O adapter para o core mora no
  consumidor, não aqui.
- O cliente do engine não entra aqui: cliente de pipe, timeout, reconexão e
  supervisão ficam em `core/crates/talune-engine-pipe`. O sidecar só cria o
  pipe e responde o protocolo de sessão.
- O servidor de sessão não produz estado de domínio: recebe o snapshot pela
  porta local `SnapshotSource`.
- O código de áudio não decide catálogo, auth, fila nem decode.
- Segredo não implementa `Debug`, erro de cofre é opaco e o acesso ao
  armazenamento acontece em thread dedicada.

## Comandos

Windows, na raiz do monorepo:

```powershell
cargo fmt --all --check
cargo test -p audio-interface -p audio-secret
cargo test -p audio-sidecar
cargo build --release -p audio-sidecar
```

Apple, em macOS:

```bash
cargo test -p audio-apple -p audio-secret-apple
cargo build --release -p audio-apple
```

`cargo build --release -p <crate>` é o gate de release; não use `--workspace`.
O módulo `coreaudio` é `cfg(target_os = "macos")`. Em Linux, as crates Apple
compilam vazias e as Windows ficam atrás de `cfg(windows)`; o cross-check de
core é feito no job Linux, e o nativo Apple no runner macOS.

## Target do Cargo

Não versione `build.target-dir`: caminho absoluto quebra no Windows e no CI.
Com o workspace único há um só `target/`. Defina
`CARGO_TARGET_DIR` no ambiente, apontando para um temporário do SO — macOS:
`export CARGO_TARGET_DIR="$TMPDIR/cargo-target"` em `~/.zshrc`; Linux:
`"${XDG_CACHE_HOME:-$HOME/.cache}/cargo-target"` ou `/tmp/cargo-target`;
Windows: `[Environment]::SetEnvironmentVariable('CARGO_TARGET_DIR', "$env:LOCALAPPDATA\Temp\cargo-target", 'User')` (limpo pelo Sensor de Armazenamento).

## Repositórios

| Repo | Papel |
| --- | --- |
| `protocol` | contrato versionado, schema e fixtures |
| `core` | núcleo portátil e transporte do engine |
| `audio` | este repo: áudio nativo |
| `design` | tokens, tipografia e assets |
| `client` | shell Tauri, UI e áudio nativo de mobile |

A raiz `Velora Audio/` é um repo meta; só versiona configuração e skills.

## Segurança

- Nenhum token, JWT, `device_code` ou URL assinada em commit, log, fixture ou
  doc.
- Nenhum bypass de DRM.
- Nenhum crate GPL, AGPL ou BUSL no grafo de dependências.
- Windows usa `windows-rs` como binding canônico de Win32, COM e WinRT.
- Sem C# e sem .NET.
