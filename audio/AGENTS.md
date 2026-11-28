# AGENTS.md — Talune Audio

Instruções para agentes de IA e humanos nesta área. Leia
[docs/route.md](docs/route.md) antes de qualquer tarefa.

## 1. Papel desta área

O cliente do produto é um só: Svelte 5 sobre Tauri 2, nos cinco alvos. Este
área contém o áudio nativo que o cliente consome. Ele só recebe código que toca
API de sistema operacional: sidecar WASAPI, servidor de named pipe, DPAPI,
armazenamento de segredo e CoreAudio.

Regra de corte: se a mudança não chama API de sistema operacional, ela não
pertence a esta área.

Não entram aqui:

- catálogo, auth, biblioteca, fila e decode;
- normalização de dados do engine, incluindo `trackResult` e `lyricsResult`;
- cliente do named pipe, timeout, reconexão e supervisão de processo, que vivem
  em `core/crates/talune-engine-pipe`; o servidor do pipe fica aqui;
- UI, janela, permissão de app e empacotamento;
- contrato e tipos do protocolo.

## 2. Dependências

- Esta área não depende de `protocol/` nem de `core/`.
- `interface/` define as portas locais de áudio. O adapter entre essas portas e
  o contrato do core mora no composition root do `client/`.
- Windows: `windows-rs` é o binding canônico de Win32, COM e WinRT. Toolchain
  MSVC. Sem C#, sem .NET.
- Linux: ALSA (`alsa` crate) com `default` roteado pelo PipeWire/WirePlumber e
  `hw` direto no exclusivo; sem API nativa do WirePlumber.
- Apple: CoreAudio em crate próprio. O crate `apple` não exige Windows e o crate
  Windows não exige macOS.
- Nenhum crate GPL, AGPL ou BUSL no grafo de dependências.

## 3. Mapa da área

| Caminho | Conteúdo |
| --- | --- |
| `interface/` | `PcmFormat`, `DeviceInfo`, `Output`, `OutputFactory`, `OutputError` e `Fallback` |
| `linux/` | ALSA: `default` via PipeWire/WirePlumber no shared e `hw` no exclusivo |
| `linux/secret/` | cofre Secret Service (libsecret/DBus) atrás do `SecretStore` |
| `session/` | servidor de sessão portátil (named pipe e Unix socket) |
| `windows/sidecar/` | `win.rs` (WASAPI), `pipe.rs` (SID, DACL e criação do named pipe) e `session/` (servidor de sessão) |
| `windows/secret/` | cofre DPAPI, `Secret` sem `Debug` e worker em thread dedicada |
| `apple/apple-audio/` | `coreaudio.rs` e `format.rs` (negociação de formato físico) |
| `docs/` | rota e status da migração |

Um workspace único; as crates Apple têm dependências `cfg(target_os = "macos")`
e as Windows `cfg(windows)`. O CHANGELOG ativo é o da raiz.

## 4. Comandos

Linux, na raiz:

```bash
cargo fmt --all --check
cargo clippy -p talune-audio-linux --all-targets -- -D warnings
cargo test -p talune-audio-linux
cargo build --release -p talune-audio-linux
```

O `cargo build --release -p <crate>` é obrigatório e não usa `--workspace`.
`--all-targets` e `cargo test` compilam dev-dependencies, que unificam features
e podem esconder feature faltante no crate publicado.

Windows:

```powershell
cargo test -p talune-audio-interface -p talune-audio-secret
cargo test -p talune-audio-sidecar
cargo build --release -p talune-audio-sidecar
```

Apple, em macOS:

```bash
cargo test -p talune-audio-apple -p talune-audio-secret-apple
cargo build --release -p talune-audio-apple
```

O gate do Windows não compila o módulo CoreAudio. O gate do Apple exige macOS por
causa do SDK e das crates `objc2`.

## 5. Invariantes

1. Nenhum segredo em commit, log, fixture ou doc.
2. O tipo `Secret` não implementa `Debug`, `Display` nem `Clone`.
3. Falha de cofre devolve erro opaco, sem caminho, motivo de SO ou conteúdo.
4. O cofre só é acessado pela thread dedicada do `SecretVault`.
5. A saída de áudio não lê token nem URL assinada.
6. Bit-perfect só quando o formato negociado é igual ao formato decodificado.
7. Exclusivo recusado cai para shared com fallback declarado, nunca em silêncio.
8. Nenhum bypass de DRM.
9. Nenhum comentário novo em código, salvo protocolo complexo e pedido
   explícito. Código se explica por nomes.
10. Mudança de comportamento atualiza `docs/status.md`, `docs/route.md` e
    `CHANGELOG.md`.
11. Commits atômicos e Conventional Commits.
12. Regra dura de camada (ADR 0005 da raiz,
    `docs/adr/0005-hard-layer-rule-client-vs-rust.md`): esta área só entrega o
    fato da saída (formato negociado, modo, fallback). Quem decide o que isso
    significa para o usuário é o core; a UI só exibe.

## 6. Fluxo

1. Ler `docs/route.md` e `docs/status.md`.
2. Confirmar se a mudança toca API de SO. Se não, ela pertence a outra área.
3. Implementar em fatia pequena com teste.
4. Rodar `cargo fmt`, `cargo clippy` e `cargo test` na árvore afetada.
5. Atualizar status, rota e changelog.
6. Commitar.

## 7. Condições de parada

Pare e pergunte antes de:

- mover para cá código de transporte, domínio ou UI;
- adicionar dependência nova sem verificar licença;
- expor segredo por `Debug`, `Display`, log ou erro;
- trocar o binding de plataforma;
- usar `unwrap()` ou `panic!` em caminho de produção;
- mudar a assinatura da porta `Output` ou `SecretStore`;
- alterar `.gitignore` para permitir artefato de build.

## 8. Shell

Windows tem Coreutils for Windows (`winget install Microsoft.Coreutils`). Use os
comandos Unix nativos no PowerShell: `ls`, `cat`, `grep`, `find`, `xargs`,
`sort`, `tee`, `head`, `tail`, `wc`. Não traduza para `Get-ChildItem`,
`Select-String` ou cmdlets equivalentes.

Se um alias do PowerShell interceptar, chame `ls.exe`/`grep.exe` ou remova o
alias. `NUL` substitui `/dev/null`. O escape do PowerShell é crase, não `\`.

## Git e branches

- Trunk-based: `main` e branches curtas. `develop`, `staging` e `release/*`
  foram aposentados no ADR 0006.
- PR para `main`; um PR vira um commit por squash. Não commite nem faça push
  direto em `main`.
- CI em PR (Linux) e em push na `main` (Windows/macOS por filtro de caminho);
  os workflows ficam na raiz.
- Release é uma tag `vX.Y.Z` na `main`; não crie tag por área.
- Conventional Commits; não use `--no-verify`.
