# Rota do Talune Audio

Atualizado em 2026-11-04. Este repositório inicia um histórico novo.

Leia este arquivo antes de qualquer tarefa. Se código e documento divergirem, o
código vence: corrija o documento antes de continuar.

## 1. Fase atual

- Onda 2A concluída: repositório criado e áudio nativo migrado de
  `talune-windows/engine` e `talune-apple/native`.
- O transporte do engine ainda não existe aqui nem no core. Ele vai para
  `talune-core/crates/talune-engine-pipe` na Onda 2B.
- O binário `taluned-win` ainda não foi remontado. As peças de SO estão neste
  repo; o loop do daemon, o framing e o despacho de domínio continuam na fonte
  arquivada.
- Nenhuma UI, catálogo, auth, fila ou decode existe neste repositório.

## 2. Implementado

| Área | Onde | Estado |
| --- | --- | --- |
| Porta de saída (`Output`, `OutputFactory`, `PcmFormat`, `DeviceInfo`, `Fallback`) | `interface/src/lib.rs` | feito; tipos locais, sem contrato |
| WASAPI shared/exclusive, dispositivo por id, bit-perfect, retry de formato | `windows/sidecar/src/win.rs` | migrado de `talune-windows/engine/src/win.rs` |
| SID do usuário, DACL e primeira instância do named pipe | `windows/sidecar/src/pipe.rs` | migrado de `talune-windows/engine/src/pipe.rs` |
| DPAPI, escrita atômica e nomes de conta seguros | `windows/secret/src/store.rs` | migrado de `talune-windows/engine/src/secret.rs` |
| Segredo sem `Debug`, erro opaco e worker em thread dedicada | `windows/secret/src/store.rs` | endurecido na migração |
| CoreAudio shared/hog, listener de device e bit-perfect | `apple/apple-audio/src/coreaudio.rs` | migrado de `talune-apple/native/src/coreaudio.rs` |
| Negociação de formato físico | `apple/apple-audio/src/format.rs` | migrado de `talune-apple/native/src/format.rs` |

Testes migrados: WASAPI (1), pipe (3), DPAPI e segredo (5), CoreAudio (7) e
porta de saída (2).

## 3. Não implementado

Não afirmar que existe:

- binário `taluned-win` remontado;
- cliente do named pipe, framing, handshake, supervisão ou reconexão;
- adapter entre `interface` e `talune-player`;
- cofre Keychain no Apple;
- CI, release, tag ou empacotamento;
- áudio nativo de mobile, que fica no `talune-client`.

## 4. Migração

| Origem | Destino | Linhas |
| --- | --- | --- |
| `talune-windows/engine/src/win.rs` | `windows/sidecar/src/win.rs` | 485 |
| `talune-windows/engine/src/pipe.rs` | `windows/sidecar/src/pipe.rs` | 199 |
| `talune-windows/engine/src/secret.rs` | `windows/secret/src/store.rs` | 193 |
| `talune-apple/native/src/coreaudio.rs` | `apple/apple-audio/src/coreaudio.rs` | 593 |
| `talune-apple/native/src/format.rs` | `apple/apple-audio/src/format.rs` | 118 |

Ficaram na fonte, de propósito:

| Caminho | Motivo |
| --- | --- |
| `talune-windows/engine/src/main.rs` | daemon, framing, handshake e despacho de domínio |
| `talune-windows/engine/src/player.rs` | monta `Player` com `talune-api` e `talune-playback` |
| `talune-windows/engine/src/{auth,catalog,library,queue,search,session,logging}.rs` | domínio ou utilitário portátil |
| `talune-windows/app/src/engine/` | cliente do pipe e supervisor |
| `talune-windows/ipc/src/lib.rs` | SID e nome do pipe pelo lado do cliente |
| `talune-apple/native/src/lib.rs` | monta `talune_player::Player` |

## 5. Próximos passos

1. Onda 2B: criar `talune-engine-pipe` no core com framing, handshake,
   supervisão e cliente do pipe.
2. Remontar o sidecar Windows sobre `talune-audio-sidecar` e
   `talune-audio-secret`, com o despacho de domínio no lugar próprio.
3. Escrever o adapter `talune-player::Output` sobre `talune-audio-interface` no
   consumidor.
4. Portar o mesmo adapter para `talune-audio-apple`.
5. Adicionar Keychain ao `apple/` quando o cliente macOS precisar de cofre.
6. Ligar CI com matriz Windows e macOS.

## 6. Comandos

Windows, na raiz:

```powershell
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Apple, em macOS:

```bash
cd apple
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## 7. Invariantes

- Áudio não conhece contrato, core, UI nem domínio.
- Transporte não entra neste repo.
- Segredo não tem `Debug`, não aparece em log e só é tocado na thread dedicada.
- Bit-perfect = formato negociado == formato decodificado.
- Fallback shared é sempre declarado.
- Nenhum crate GPL, AGPL ou BUSL.
- `windows-rs` é o binding canônico no Windows.
