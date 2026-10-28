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

## Fluxo

1. Spec em `docs/specs`.
2. Tipo Rust e schema.
3. Fixture.
4. Teste.
5. Bump de versão e changelog.
6. Core e apps consomem a tag.

## Skills

`.agents/skills`: `rust`, `api-and-interface-design`, `spec-driven-development`,
`testing`, `clean-code`, `documentation-and-adrs`, `git-workflow-and-versioning`,
`security-best-practices`.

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
