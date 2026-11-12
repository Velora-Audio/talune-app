# AGENTS.md — Talune Audio

Instruções para agentes de IA e humanos neste repositório. Leia
[docs/route.md](docs/route.md) antes de qualquer tarefa.

## 1. Papel deste repo

O cliente do produto é um só: Svelte 5 sobre Tauri 2, nos cinco alvos. Este
repositório contém o áudio nativo que ele consome. Ele só recebe código que toca
API de sistema operacional: sidecar WASAPI, servidor de named pipe, DPAPI,
armazenamento de segredo e CoreAudio.

Regra de corte: se a mudança não chama API de sistema operacional, ela não
pertence a este repositório.

Não entram aqui:

- catálogo, auth, biblioteca, fila e decode;
- normalização de dados do engine, incluindo `trackResult` e `lyricsResult`;
- cliente do named pipe, timeout, reconexão e supervisão de processo, que vivem
  em `talune-core/crates/talune-engine-pipe`; o servidor do pipe fica aqui;
- UI, janela, permissão de app e empacotamento;
- contrato e tipos do protocolo.

## 2. Dependências

- Este repo não depende de `talune-protocol` nem de `talune-core`.
- `interface/` define as portas locais de áudio. O adapter entre essas portas e
  o contrato do core mora no composition root do `talune-client`.
- Windows: `windows-rs` é o binding canônico de Win32, COM e WinRT. Toolchain
  MSVC. Sem C#, sem .NET.
- Apple: CoreAudio em crate próprio. O crate `apple` não exige Windows e o crate
  Windows não exige macOS.
- Nenhum crate GPL, AGPL ou BUSL no grafo de dependências.

## 3. Mapa do repositório

| Caminho | Conteúdo |
| --- | --- |
| `interface/` | `PcmFormat`, `DeviceInfo`, `Output`, `OutputFactory`, `OutputError` e `Fallback` |
| `windows/sidecar/` | `win.rs` (WASAPI), `pipe.rs` (SID, DACL e criação do named pipe) e `session/` (servidor de sessão) |
| `windows/secret/` | cofre DPAPI, `Secret` sem `Debug` e worker em thread dedicada |
| `apple/apple-audio/` | `coreaudio.rs` e `format.rs` (negociação de formato físico) |
| `docs/` | rota e status da migração |
| `CHANGELOG.md` | release e mudanças por versão |

`apple/` é um workspace Cargo separado. A raiz cobre os crates Windows.

## 4. Comandos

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

`cargo build --release` é obrigatório. `--all-targets` e `cargo test` compilam
as dev-dependencies, que unificam as features das dependências normais e
escondem feature faltante no crate publicado. O build de release compila só as
dependências normais, como faz um consumidor. Foi assim que `tokio/macros`
faltou e o gate antigo passou.

Apple, em macOS:

```bash
cd apple
cargo fmt --all --check
cargo build --release
cargo clippy --all-targets -- -D warnings
cargo test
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
    `docs/adr/0005-hard-layer-rule-client-vs-rust.md`): este repo só entrega o
    fato da saída (formato negociado, modo, fallback). Quem decide o que isso
    significa para o usuário é o core; a UI só exibe.

## 6. Fluxo

1. Ler `docs/route.md` e `docs/status.md`.
2. Confirmar se a mudança toca API de SO. Se não, ela pertence a outro repo.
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

## 9. Git e branches

| Branch | Papel | Origem | Destino |
| --- | --- | --- | --- |
| `main` | produção; única que roda CI | `staging`, `release/*` ou `hotfix/*` | tag |
| `staging` | pré-release | `develop` ou `release/*` | `main` |
| `develop` | integração; default branch | `feat/`, `fix/`, `docs/*` | `staging` |
| `feat/`, `fix/`, `docs/*` etc. | trabalho curto | `develop` | `develop` |
| `release/x.y.z` | estabilização | `develop` | `staging` e `main` |
| `hotfix/*` | correção urgente | `main` | `main` e `develop` |

- CI roda só em push na `main`; `develop`, `staging`, `release/*`, `hotfix/*`, feature e PR não disparam pipeline. O gate local é a barreira antes do merge.
- Nunca commit ou push direto em `main`; o merge vem de `staging` ou `release/*`.
- Tag `vX.Y.Z` por repo, cobrindo as duas árvores Cargo, só com entrada
  `[X.Y.Z]` no `CHANGELOG.md`.
- 1.0.0 do produto (decisão do dono em 2026-11-11): workspace e crates Apple
  em 1.0.0, tag `v1.0.0`.
- Só o dono cria tag.
- Nunca reescreva tag publicada.
- Não use `--no-verify`.
- Fluxo, versão e tag: skill `talune-release-and-versioning` na raiz e ADR 0003.
