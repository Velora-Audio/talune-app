# AGENTS.md — Talune Protocol

Leia [docs/README.md](docs/README.md) antes de mudar o contrato.

## Papel

Este repositório é a única fonte do contrato entre core e apps. Não contém
regra de negócio, áudio, UI ou dependência de plataforma.

## Regras

1. Mudança de contrato começa aqui, nunca em um app.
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

## Versão

- A wire é `MAJOR.MINOR`, sem PATCH. Fonte: `PROTOCOL_MAJOR` e `PROTOCOL_MINOR`
  em `src/lib.rs`.
- O crate tem versão de artefato `MAJOR.MINOR.PATCH` no `Cargo.toml`; ela não
  substitui a wire.
- A tag `vX.Y.Z` nomeia a wire, com o terceiro número sempre `0`. Tag não existe
  sem entrada `## [X.Y.Z]` no `CHANGELOG.md` com a versão do crate.
- Só o dono cria, move ou apaga tag. A tabela de mapeamento está no ADR 0003 da
  raiz (`docs/adr/0003-wire-and-artifact-versioning.md`).

## Fluxo

1. Spec em `docs/specs`.
2. Tipo Rust e schema.
3. Fixture.
4. Teste.
5. Bump de versão e changelog.
6. Core e apps consomem a tag.

## Skills

Processo: plugin `superpowers` (`brainstorming`, `writing-plans`,
`test-driven-development`, `requesting-code-review`, `receiving-code-review`,
`verification-before-completion`, `using-git-worktrees`,
`finishing-a-development-branch`).

Stack local (`.agents/skills`): `rust`, `testing`, `clean-code`,
`security-best-practices`, `ci-cd-best-practices`.

## Paridade entre clientes

Os clientes são pareados por form factor: `talune-windows` ↔ `talune-apple/macos`
e `talune-android` ↔ `talune-apple/ios`. O contrato serve aos dois pares.

- O wire carrega o que os quatro clientes precisam. Feature de experiência que
  vale para dois ou mais clientes entra aqui como contrato; a implementação
  compartilhada vai para `talune-core` quando não depender de plataforma.
- Regra de experiência não entra aqui: tela, texto e estado de UI ficam no app.
- Regra de negócio igual nos pares vive em `talune-core`; o contrato só a
  transporta.
- Auth, catálogo, biblioteca, faixa e fila têm uma implementação só, no core. O
  que muda por plataforma é o transporte, não a regra. Bug corrigido no core vale
  para os quatro clientes.
- Método, evento ou campo novo entra nos fixtures e no `FakeDaemon` para os
  clientes dos dois pares testarem o mesmo caso.
- Diferença que só existe em uma plataforma é registrada como diferença na spec,
  não escondida no app.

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

- `main` é protegida por convenção: não commite nem faça push direto nela.
- Crie branch curta: `feat/...`, `fix/...`, `docs/...`, `test/...`, `refactor/...`, `chore/...`, `ci/...`, `build/...`, `perf/...`, `hotfix/...`, `release/...`, `audit/...` ou `integration/...`.
- Instale os hooks locais com `./scripts/install-git-hooks.sh` (macOS/Linux) ou `.\scripts\install-git-hooks.ps1` (Windows).
- Os hooks bloqueiam commit/push em `main`/`develop`, validam Conventional Commits e checam whitespace.
- Não use `--no-verify`. Se o hook falhar, corrija a causa.
- Mudança entra por PR; o CI é o gate final. O plano gratuito do GitHub não oferece branch protection em repo privado, então o hook local é a primeira barreira e o CI é a segunda.
