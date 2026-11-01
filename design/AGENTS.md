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

Processo: plugin `superpowers` (`brainstorming`, `writing-plans`,
`test-driven-development`, `requesting-code-review`, `receiving-code-review`,
`verification-before-completion`, `using-git-worktrees`,
`finishing-a-development-branch`).

Stack local (`.agents/skills`): `design-systems`, `ui-design`, `ux-design`,
`clean-code`, `testing`, `security-best-practices`, `ci-cd-best-practices`.

## Paridade entre clientes

Os clientes são pareados por form factor: `talune-windows` ↔ `talune-apple/macos`
e `talune-android` ↔ `talune-apple/ios`.

- Token novo ou alterado vale para os quatro clientes e é regenerado para XAML,
  Swift e Compose no mesmo commit.
- Componente e layout não moram aqui: só token, asset e regra de uso.
- Contraste e movimento são verificados nos quatro clientes.
- A implementação de cada plataforma é nativa; o token garante a mesma
  experiência, não a mesma árvore de componentes.
- Asset que só existe em uma plataforma é registrado na spec com a licença e o
  motivo.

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

## Git e branches

- `main` é protegida por convenção: não commite nem faça push direto nela.
- Crie branch curta: `feat/...`, `fix/...`, `docs/...`, `test/...`, `refactor/...`, `chore/...`, `ci/...`, `build/...`, `perf/...`, `hotfix/...`, `release/...`, `audit/...` ou `integration/...`.
- Instale os hooks locais com `./scripts/install-git-hooks.sh` (macOS/Linux) ou `.\scripts\install-git-hooks.ps1` (Windows).
- Os hooks bloqueiam commit/push em `main`/`develop`, validam Conventional Commits e checam whitespace.
- Não use `--no-verify`. Se o hook falhar, corrija a causa.
- Mudança entra por PR; o CI é o gate final. O plano gratuito do GitHub não oferece branch protection em repo privado, então o hook local é a primeira barreira e o CI é a segunda.
