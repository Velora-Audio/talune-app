# Talune Audio

> Repositório privado: https://github.com/Velora-Audio/talune-audio

Áudio nativo do Talune. Contém só o que toca API de sistema operacional: saída
WASAPI, servidor de named pipe, cofre DPAPI e saída CoreAudio. Não contém
domínio, transporte, contrato nem UI.

## Escopo

| Domínio | Responsabilidade |
| --- | --- |
| Windows | WASAPI shared/exclusive, seleção de dispositivo, bit-perfect |
| Windows | Named pipe por SID do usuário, com DACL e primeira instância exclusiva |
| Windows | DPAPI, escrita atômica do cofre e worker dedicado |
| Apple | CoreAudio shared/hog, negociação de formato físico e bit-perfect |

Fora do escopo: catálogo, auth, biblioteca, fila, decode, normalização de
`trackResult`/`lyricsResult`, UI, janela, empacotamento, cliente do named pipe,
framing, handshake e supervisão de processo.

## Crates

```
interface/          portas de saída e tipos de áudio
windows/sidecar/    saída WASAPI e primitivas do named pipe
windows/secret/     cofre DPAPI, segredo e worker dedicado
apple/apple-audio/  saída CoreAudio
```

São duas árvores Cargo. A raiz cobre `interface`, `windows/sidecar` e
`windows/secret`. `apple/` tem workspace próprio porque o módulo CoreAudio
depende do SDK da Apple.

## Fronteiras

- Nenhum crate conhece `talune-protocol` nem `talune-core`.
- `interface/` define a porta local de saída. O adapter para o core mora no
  consumidor, não aqui.
- O transporte do engine não entra aqui: cliente de pipe, framing, handshake,
  timeout, reconexão e supervisão ficam em `talune-core`.
- O código de áudio não decide catálogo, auth, fila nem decode.
- Segredo não implementa `Debug`, erro de cofre é opaco e o acesso ao
  armazenamento acontece em thread dedicada.

## Comandos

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

O módulo `coreaudio` é `cfg(target_os = "macos")`. Em Windows, a árvore `apple/`
compila só `format.rs`; a verificação do CoreAudio exige macOS.

## Repositórios

| Repo | Papel |
| --- | --- |
| `talune-protocol` | contrato versionado, schema e fixtures |
| `talune-core` | núcleo portátil e transporte do engine |
| `talune-audio` | este repo: áudio nativo |
| `talune-design` | tokens, tipografia e assets |
| `talune-client` | shell Tauri, UI e áudio nativo de mobile |

A raiz `Velora Audio/` é um repo meta; só versiona configuração e skills.

## Segurança

- Nenhum token, JWT, `device_code` ou URL assinada em commit, log, fixture ou
  doc.
- Nenhum bypass de DRM.
- Nenhum crate GPL, AGPL ou BUSL no grafo de dependências.
- Windows usa `windows-rs` como binding canônico de Win32, COM e WinRT.
- Sem C# e sem .NET.
