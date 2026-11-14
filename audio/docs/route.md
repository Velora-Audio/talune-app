# Rota do Talune Audio

Atualizado em 2026-11-04. Este repositório inicia um histórico novo.

Leia este arquivo antes de qualquer tarefa. Se código e documento divergirem, o
código vence: corrija o documento antes de continuar.

## 1. Fase atual

- Onda 2A concluída: repositório criado e áudio nativo migrado de
  `talune-windows/engine` e `talune-apple/native`.
- Onda 2B concluída no `talune-core`: `talune-engine-pipe` fala o lado cliente
  do protocolo de sessão.
- Onda 2C concluída: o sidecar responde `Hello`, `session.open`,
  `session.subscribe`, `session.resync`, `session.close` e `session.shutdown`.
- O binário `taluned-win` ainda não foi remontado. As peças de SO e o servidor
  de sessão estão neste repo. O composition root fica no `talune-client`; o
  despacho de domínio fica em `talune-core/crates/talune-engine-dispatch` e é
  injetado por ele. Os dois papéis continuam na fonte aposentada, fora do
  workspace.
- Nenhuma UI, catálogo, auth, fila ou decode existe neste repositório.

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

- binário `taluned-win` remontado;
- loop de aceitação do pipe no composition root do `talune-client` e despacho
  de `status`, `queue.get` e demais métodos de domínio em
  `talune-core/crates/talune-engine-dispatch`;
- cliente do named pipe, framing do cliente, handshake do cliente, supervisão ou
  reconexão, que vivem em `talune-core/crates/talune-engine-pipe`;
- adapter entre `interface` e `talune-player`;
- cofre Keychain validado em macOS (`apple/secret` existe com paridade DPAPI,
  mas o gate macOS ainda não rodou);
- release, tag ou empacotamento;
- áudio nativo de mobile, que fica no `talune-client`.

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

1. Montar o composition root `taluned-win` no `talune-client` sobre
   `talune-audio-sidecar` e `talune-audio-secret`; ele cria o pipe, aceita a
   conexão e chama `session::serve`.
2. Injetar o despacho de `talune-core/crates/talune-engine-dispatch` no
   composition root do `talune-client`. O servidor de sessão deste repo não
   interpreta domínio: recebe o snapshot pela porta local `SnapshotSource`,
   implementada pelo consumidor.
3. Escrever o adapter `talune-player::Output` sobre `talune-audio-interface` no
   consumidor.
4. Portar o mesmo adapter para `talune-audio-apple`.
5. Validar o Keychain em runner macOS (`cd apple`: `fmt`, `build --release`,
   `clippy`, `test` cobrindo `apple/secret`) antes de o cliente macOS consumir
   o cofre.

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
- Cliente de transporte não entra neste repo. O servidor do pipe entra; o
  cliente, framing do cliente, timeout, reconexão e supervisão ficam no core.
- O servidor de sessão não interpreta `state` nem métodos de domínio; só
  serializa, numera e filtra. A porta local `SnapshotSource` é implementada
  pelo consumidor.
- O despacho de domínio não mora aqui. Ele fica em
  `talune-core/crates/talune-engine-dispatch`, é portátil e é injetado pelo
  composition root do `talune-client`.
- Snapshot e `seq` são estáveis por conexão; nenhum evento incremental atravessa
  a montagem do snapshot.
- Segredo não tem `Debug`, não aparece em log e só é tocado na thread dedicada.
- Bit-perfect = formato negociado == formato decodificado.
- Fallback shared é sempre declarado.
- Nenhum crate GPL, AGPL ou BUSL.
- `windows-rs` é o binding canônico no Windows.
