# AGENTS.md — Talune Design

Leia [docs/architecture.md](docs/architecture.md) antes de mudar token.

## Papel

Este repositório é a fonte única de cor, tipografia, espaçamento, raio,
movimento e assets. Não contém tela, regra de negócio ou código de produto.

## Regras

1. Token canônico vive em `tokens/talune.tokens.json`.
2. App não declara cor ou tamanho literal.
3. Mudança de token exige regenerar os artefatos dos apps.
4. Contraste mínimo 4.5:1 para texto.
5. Movimento respeita `prefers-reduced-motion`.
6. Fonte proprietária só entra com licença de distribuição.
7. Asset novo precisa de origem e licença registradas.
8. Nenhum comentário novo em código, salvo exceção explícita.
9. Commits atômicos, Conventional Commits.

## Fluxo

1. Decidir o token.
2. Atualizar o JSON.
3. Atualizar a spec.
4. Regenerar XAML/Swift/Compose.
5. Validar contraste e build dos apps.

## Skills

`.agents/skills`: `design-systems`, `ui-design`, `ux-design`,
`clean-code`, `spec-driven-development`, `testing`,
`documentation-and-adrs`, `git-workflow-and-versioning`,
`security-best-practices`.

## Condições de parada

Pare e pergunte antes de:

- adicionar fonte sem licença;
- copiar asset de terceiro;
- mudar a paleta base;
- quebrar contraste;
- remover token usado por app.

## Shell

Windows tem Coreutils for Windows (`winget install Microsoft.Coreutils`). Use
os comandos Unix nativos no PowerShell: `ls`, `cat`, `grep`, `find`, `xargs`,
`sort`, `tee`, `head`, `tail`, `wc`. Não traduza para `Get-ChildItem`,
`Select-String` ou cmdlets equivalentes.

Se um alias do PowerShell interceptar, chame `ls.exe`/`grep.exe` ou remova o
alias. `NUL` substitui `/dev/null`. O escape do PowerShell é crase, não `\`.
`dir`, `more`, `expand`, `kill`, `timeout` e `whoami` não são fornecidos.
