# AGENTS.md — Talune Design

Leia [docs/architecture.md](docs/architecture.md) antes de mudar token.

## Papel

Esta área é a fonte única de cor, tipografia, espaçamento, raio,
movimento e assets. Não contém tela, regra de negócio ou código de produto.

## Regras

1. Token canônico vive em `tokens/talune.tokens.json`.
2. App não declara cor ou tamanho literal.
3. Mudança de token exige regenerar os artefatos do cliente.
4. Contraste mínimo 4.5:1 para texto.
5. Movimento respeita `prefers-reduced-motion`.
6. Fonte proprietária só entra com licença de distribuição.
7. Asset novo precisa de origem e licença registradas.
8. Nenhum comentário novo em código, salvo exceção explícita.
9. Commits atômicos, Conventional Commits.
10. Regra dura de camada (ADR 0005 da raiz,
    `docs/adr/0005-hard-layer-rule-client-vs-rust.md`): esta área entrega token e
    asset, nunca decisão de produto. A UI só formata e traduz o que o core devolve.

## Fluxo

1. Decidir o token.
2. Atualizar o JSON.
3. Atualizar a spec.
4. Regenerar os artefatos de token e validar contraste.
5. Validar o consumo no cliente.

## Skills

As skills ficam só em `.agents/skills` na raiz, com um único
`skills-lock.json`. Esta área não mantém cópia nem lock próprio.
Invoque a skill relevante antes de tarefa grande: spec, implementação, review,
debug ou release.

## Cliente único

O produto tem um cliente: Svelte 5 com runes sobre Tauri 2, nos cinco alvos:
Windows 11, macOS 13+, Android, iOS 16.4+ e Android TV. `talune-windows`,
`talune-apple` e `talune-android` estão arquivados.

- Token novo ou alterado vale para os cinco alvos e chega ao cliente como CSS.
- Componente e layout não moram aqui: só token, asset e regra de uso.
- Contraste e movimento são verificados no cliente único.
- A implementação de tela é uma só; diferenças de plataforma ficam no token e
  em plugin nativo de áudio.
- Asset que só existe em uma plataforma é registrado na spec com a licença e o
  motivo.

## Condições de parada

Pare e pergunte antes de:

- adicionar fonte sem licença;
- copiar asset de terceiro;
- mudar a paleta base;
- quebrar contraste;
- remover token usado pelo cliente.

## Shell

Windows tem Coreutils for Windows (`winget install Microsoft.Coreutils`). Use
os comandos Unix nativos no PowerShell: `ls`, `cat`, `grep`, `find`, `xargs`,
`sort`, `tee`, `head`, `tail`, `wc`. Não traduza para `Get-ChildItem`,
`Select-String` ou cmdlets equivalentes.

Se um alias do PowerShell interceptar, chame `ls.exe`/`grep.exe` ou remova o
alias. `NUL` substitui `/dev/null`. O escape do PowerShell é crase, não `\`.
`dir`, `more`, `expand`, `kill`, `timeout` e `whoami` não são fornecidos.

## Git e branches

- Trunk-based: `main` e branches curtas. `develop`, `staging` e `release/*`
  foram aposentados no ADR 0006.
- PR para `main`; um PR vira um commit por squash. Não commite nem faça push
  direto em `main`.
- CI em PR (Linux) e em push na `main` (Windows/macOS por filtro de caminho);
  os workflows ficam na raiz.
- Release é uma tag `vX.Y.Z` na `main`; não crie tag por área.
- Conventional Commits; não use `--no-verify`.
