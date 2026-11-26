# AGENTS.md — Talune Protocol

Leia [docs/README.md](docs/README.md) antes de mudar o contrato.

## Papel

Este repositório é a única fonte do contrato entre core, áudio e cliente. Não
contém regra de negócio, áudio, UI ou dependência de plataforma.

## Regras

1. Mudança de contrato começa aqui, nunca no cliente.
2. Minor só adiciona campo opcional, método ou capability.
3. Major quebra e exige janela de suporte.
4. Valor extensível usa código string. Enum fechado não entra no wire format.
5. Campo desconhecido é ignorado por ambos os lados.
6. Toda mensagem nova ganha fixture em `fixtures/`.
7. `response` tem `result` ou `error`, nunca os dois.
8. Nenhum token, URL assinada ou dado de usuário em fixture.
9. Nenhum comentário novo em código, salvo protocolo complexo.
10. `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings` e
    `cargo test` precisam estar verdes.
11. Regra dura de camada (ADR 0005 da raiz,
    `docs/adr/0005-hard-layer-rule-client-vs-rust.md`): o contrato entrega
    dado derivado já estruturado e tipado, para a UI não inferir campo (R2). Campo
    ausente no contrato desabilita o controle no cliente; não se simula (R8).

## Versão

- A wire é `MAJOR.MINOR`, sem PATCH. Fonte: `PROTOCOL_MAJOR` e `PROTOCOL_MINOR`
  em `src/lib.rs`.
- O crate tem versão de artefato `MAJOR.MINOR.PATCH` no `Cargo.toml`; ela não
  substitui a wire.
- A tag `vX.Y.Z` nomeia a wire, com o terceiro número sempre `0`. Tag não existe
  sem entrada `## [X.Y.Z]` no `CHANGELOG.md` com a versão do crate.
- Só o dono cria, move ou apaga tag. A tabela de mapeamento está no ADR 0003 da
  raiz (`docs/adr/0003-wire-and-artifact-versioning.md`).
- 1.0.0 do produto (decisão do dono em 2026-11-11): crate 1.0.0, wire 1.23,
  tag `v1.23.0`. A tag do protocolo nomeia a wire, não o crate.

## Fluxo

1. Spec em `docs/specs`.
2. Tipo Rust e schema.
3. Fixture.
4. Teste.
5. Bump de versão e changelog.
6. `talune-core`, `talune-audio` e `talune-client` consomem a tag, na ordem da
   release.

## Skills

Processo: plugin `superpowers` (`brainstorming`, `writing-plans`,
`test-driven-development`, `requesting-code-review`, `receiving-code-review`,
`verification-before-completion`, `using-git-worktrees`,
`finishing-a-development-branch`).

Stack local (`.agents/skills`): `rust`, `testing`, `clean-code`,
`security-best-practices`, `ci-cd-best-practices`.

## Consumidores e alvos

Há um cliente só: Svelte 5 com runes sobre Tauri 2, em cinco alvos: Windows 11,
macOS 13+, Android, iOS 16.4+ e Android TV.

- O wire é falado por `talune-engine-pipe` (framing e named pipe no Windows).
  O `talune-engine-dispatch`, no mesmo repo, interpreta método, params e
  resultado. `talune-audio` serve o pipe do engine; não fala a wire.
- O composition root do `talune-client` injeta o despacho e o áudio. Ele não
  mapeia método, não valida parâmetro de domínio e não implementa catálogo,
  auth, fila ou decode.
- O wire carrega o que o cliente único precisa nos cinco alvos. Feature que vale
  para mais de um alvo entra aqui como contrato; a implementação compartilhada
  vai para `talune-core` quando não depender de plataforma.
- Regra de experiência não entra aqui: tela, texto e estado de UI ficam no
  cliente.
- Auth, catálogo, biblioteca, faixa e fila têm uma implementação só, no core. O
  que muda por alvo é o transporte, não a regra. Bug corrigido no core vale para
  os cinco alvos.
- Método, evento ou campo novo entra nos fixtures e no `FakeDaemon` para o
  despacho e o root testarem o mesmo caso.
- Diferença que só existe em um alvo é registrada como diferença na spec, não
  escondida no cliente.
- `talune-windows`, `talune-apple` e `talune-android` foram aposentados e não
  fazem parte do workspace.

## Condições de parada

Pare e pergunte antes de:

- remover campo, método ou evento;
- mudar semântica de mensagem existente;
- mudar o major sem plano de migração;
- colocar segredo em fixture ou schema.

## Shell

Windows tem Coreutils for Windows (`winget install Microsoft.Coreutils`). Use
os comandos Unix nativos no PowerShell: `ls`, `cat`, `grep`, `find`, `xargs`,
`sort`, `tee`, `head`, `tail`, `wc`. Não traduza para `Get-ChildItem`,
`Select-String` ou cmdlets equivalentes.

Se um alias do PowerShell interceptar, chame `ls.exe`/`grep.exe` ou remova o
alias. `NUL` substitui `/dev/null`. O escape do PowerShell é crase, não `\`.
`dir`, `more`, `expand`, `kill`, `timeout` e `whoami` não são fornecidos.

## Git e branches

- `main` é produção e a única branch com CI; `staging` é pré-release; `develop` é integração; `release/x.y.z` estabiliza. O fluxo é feature → develop → staging → main.
- `main` é protegida por convenção: não commite nem faça push direto nela; o merge vem de `staging` ou `release/x.y.z`.
- Crie branch curta: `feat/...`, `fix/...`, `docs/...`, `test/...`, `refactor/...`, `chore/...`, `ci/...`, `build/...`, `perf/...`, `hotfix/...`, `release/...`, `audit/...` ou `integration/...`.
- Instale os hooks locais com `./scripts/install-git-hooks.sh` (macOS/Linux) ou `.\scripts\install-git-hooks.ps1` (Windows).
- Os hooks bloqueiam commit/push em `main`/`develop`, validam Conventional Commits e checam whitespace.
- Não use `--no-verify`. Se o hook falhar, corrija a causa.
- CI roda só em push na `main`; PR, develop, staging, release e feature não disparam pipeline. O gate local é a barreira antes do merge.

## Modelos e custo

Teto por 1M de tokens: input **$1,50** e output **$2,50**. Modelo acima do teto não entra em agente, default ou fallback.

| Contexto | Modelo |
|---|---|
| Leitura e análise em massa | `opencode/deepseek-v4.1-flash-free` |
| Código geral | `opencode-go/deepseek-v4.1-flash` |
| Patch pequeno/médio | `opencode-go/qwen3.8-flash` |
| Terminal/DevOps | `opencode-go/glm-5.3-flash` |
| Contexto >200K, PDF ou imagem | `antigravity-shim/gemini-4-argon-high` |
| Tarefa difícil | `opencode-go/deepseek-v4.1-flash#xhigh` |

- Nunca use `opencode-go/gemini-4-argon`. Custa $2/$10 por 1M.
- Rota de assinatura (`claude-agent`, `claude-luciana`, `antigravity-shim`) consome cota. Não é `$0`.
- Nomeie o modelo no prompt do subagente. O modelo é fixo no frontmatter.
- `max` só com pedido explícito.
