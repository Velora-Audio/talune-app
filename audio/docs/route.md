# Rota do Talune Audio

Atualizado em 2026-11-26. Esta é a área `audio/` do monorepo, não um repo
separado.

Leia este arquivo antes de qualquer tarefa. Se código e documento divergirem, o
código vence: corrija o documento antes de continuar.

## 1. Fase atual

- Área `audio/` no workspace único; o áudio nativo foi migrado de
  `talune-windows/engine` e `talune-apple/native` para `windows/` e `apple/`.
- O transporte do engine fala o lado cliente em
  `core/crates/talune-engine-pipe`; o servidor do pipe está em
  `audio/windows/sidecar`.
- O `taluned-win` está implementado em `client/engine`; o composition root e o
  despacho (`core/crates/talune-engine-dispatch`) ficam no cliente/core.
- UI, catálogo, auth, fila e decode vivem em `client/`/`core/`, não aqui.
- Linux (`audio/linux`, Unix socket e Secret Service) é a fase 7.

## 2. Implementado

| Área | Onde | Estado |
| --- | --- | --- |
| Porta de saída (`Output`, `OutputFactory`, `PcmFormat`, `DeviceInfo`, `Fallback`) | `interface/src/lib.rs` | feito; tipos locais, sem contrato |
| WASAPI shared/exclusive, dispositivo por id, bit-perfect, ordem de candidatos com container alterno de 24 bits e tradução 24/24 para 32/24 no `write`, exclusivo por polling antes de evento com buffer de dezesseis períodos e espera de polling dimensionada pela taxa, consulta de espaço antes de esperar com nova tentativa após espera só quando cheio, prefill do buffer antes do `Start`, dreno sem `GetCurrentPadding` quando ele não é legível, queda para shared com fallback declarado quando o exclusivo é recusado, sonda de layouts exclusivos | `windows/sidecar/src/win.rs` | migrado de `talune-windows/engine/src/win.rs` |
| Seleção normalizada (`None`/vazio/`"default"` = padrão do sistema), decisão pura de reabertura (`decide()`), `DefaultWatcher` (`OnDefaultDeviceChanged`/`OnDeviceRemoved` via `wasapi`), `reopen_shared_default` no shared com fallback declarado e `write_recovery()` com nova tentativa silenciosa na escrita; exclusivo mantém erro | `windows/sidecar/src/default.rs` + `reopen_shared_default` em `win.rs` | novo |
| SID do usuário, DACL e primeira instância do named pipe | `windows/sidecar/src/pipe.rs` | migrado de `talune-windows/engine/src/pipe.rs` |
| Negociação, snapshot, `seq`, assinatura e encerramento da sessão do pipe | `windows/sidecar/src/session/` | feito; servidor sem domínio |
| DPAPI, escrita atômica e nomes de conta seguros | `windows/secret/src/store.rs` | migrado de `talune-windows/engine/src/secret.rs` |
| Keychain, erro opaco e worker em thread dedicada | `apple/secret/src/store.rs` | feito, mesma API do DPAPI; gate macOS pendente |
| Segredo sem `Debug`, erro opaco e worker em thread dedicada | `windows/secret/src/store.rs` | endurecido na migração |
| CoreAudio shared/hog, listener de device e bit-perfect | `apple/apple-audio/src/coreaudio.rs` | migrado de `talune-apple/native/src/coreaudio.rs` |
| Negociação de formato físico | `apple/apple-audio/src/format.rs` | migrado de `talune-apple/native/src/format.rs` |

Testes no workspace Windows: 79 executados e 4 ignorados (as sondas de
hardware, em `windows/sidecar/src/win.rs`). Os 11 de
`windows/sidecar/src/default.rs` cobrem a decisão pura (modo + seleção +
evento), `write_recovery()` e o registro do watcher, sem hardware. O servidor de
sessão do pipe acrescenta 24 testes, todos em `windows/sidecar/src/session/`. No workspace Apple, a negociação de formato tem 7 testes, que rodam em Windows, e
o CoreAudio tem 6, que exigem macOS.

As sondas de hardware precisam de `--test-threads=1`: elas disputam o mesmo
dispositivo em modo exclusivo e falsificam o resultado uma da outra quando
rodam em paralelo.

## 3. Não implementado

Não afirmar que existe:

- integração do shell Linux com o root Unix socket (o root e o
  `UnixConnector` existem; o `src-tauri` Linux ainda responde
  `engine_unavailable`);
- empacotamento Linux (`.deb`/binário; Flatpak depois);
- watcher de dispositivo padrão no Linux (o `default` é aberto no início;
  troca de padrão ao vivo fica para o PipeWire nativo);
- native PipeWire stream (registry/quantum/rota); hoje o shared usa
  `pipewire-alsa`;
- validação de hardware CoreAudio/Keychain no runner macOS;
- áudio nativo de mobile, que fica no `client/`.

## 4. Migração

| Origem | Destino | Linhas |
| --- | --- | --- |
| `talune-windows/engine/src/win.rs` | `windows/sidecar/src/win.rs` | 485 |
| `talune-windows/engine/src/pipe.rs` | `windows/sidecar/src/pipe.rs` | 199 |
| `talune-windows/engine/src/secret.rs` | `windows/secret/src/store.rs` | 193 |
| `talune-apple/native/src/coreaudio.rs` | `apple/apple-audio/src/coreaudio.rs` | 593 |
| `talune-apple/native/src/format.rs` | `apple/apple-audio/src/format.rs` | 118 |

Ficaram na fonte arquivada, de propósito:

| Caminho | Motivo |
| --- | --- |
| `talune-windows/engine/src/main.rs` | daemon, framing, handshake e despacho de domínio |
| `talune-windows/engine/src/player.rs` | monta `Player` com `talune-api` e `talune-playback` |
| `talune-windows/engine/src/{auth,catalog,library,queue,search,session,logging}.rs` | domínio ou utilitário portátil |
| `talune-windows/app/src/engine/` | cliente do pipe e supervisor |
| `talune-windows/ipc/src/lib.rs` | SID e nome do pipe pelo lado do cliente |
| `talune-apple/native/src/lib.rs` | monta `talune_player::Player` |

O código veio de `talune-windows` e `talune-apple`, hoje aposentados e fora do
workspace. A tabela
acima é a referência escrita para o `diff -r` de conferência e para a validação
do CoreAudio em macOS, que ainda não rodou.

## 5. Próximos passos

1. Ligar o shell Linux (`client/src-tauri`) ao `UnixConnector` e ao root
   `taluned-win`; hoje a UI ainda vê `engine_unavailable`.
2. Fechar o empacotamento Linux (`.deb`/binário antes do Flatpak).
3. Trocar o `pipewire-alsa` por um stream PipeWire nativo quando a troca de
   dispositivo/quantum ao vivo entrar.
4. Validar CoreAudio/Keychain no runner macOS e as sondas de hardware Windows
   com `--test-threads=1`.
5. Revisar o nome `taluned-win` no Linux (o binário é o mesmo root; renomear é
   decisão de produto).

## 6. Comandos

Windows, na raiz:

```powershell
cargo fmt --all --check
cargo build --release
cargo clippy --all-targets -- -D warnings
cargo test
cargo check --target aarch64-apple-darwin
cargo check --target aarch64-apple-ios
cargo check --target aarch64-linux-android
```

`cargo build --release` é obrigatório. `--all-targets` e `cargo test` trazem as
dev-dependencies, unificam features e escondem feature faltante no crate
publicado. O build de release só compila dependência normal.

Apple, em macOS:

```bash
cd apple
cargo fmt --all --check
cargo build --release
cargo clippy --all-targets -- -D warnings
cargo test
```

## 7. Invariantes

- Áudio não conhece contrato, core, UI nem domínio.
- Cliente de transporte não entra nesta área. O servidor do pipe entra; o
  cliente, framing, timeout, reconexão e supervisão ficam no core.
- O servidor de sessão não interpreta `state` nem métodos de domínio; só
  serializa, numera e filtra. A porta local `SnapshotSource` é implementada
  pelo consumidor.
- O despacho de domínio não mora aqui. Ele fica em
  `core/crates/talune-engine-dispatch`, é portátil e é injetado pelo
  composition root em `client/`.
- Snapshot e `seq` são estáveis por conexão; nenhum evento incremental atravessa
  a montagem do snapshot.
- Segredo não tem `Debug`, não aparece em log e só é tocado na thread dedicada.
- Bit-perfect = formato negociado == formato decodificado.
- Fallback shared é sempre declarado.
- Nenhum crate GPL, AGPL ou BUSL.
- `windows-rs` é o binding canônico no Windows.
