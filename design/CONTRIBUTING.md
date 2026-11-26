# Contributing — design

1. Leia [AGENTS.md](AGENTS.md) e o ADR 0005 da raiz.
2. Verifique `docs/status.md`; ele vence `route.md`.
3. Mudança de token/contrato começa em `protocol/` quando afeta a wire.
4. Implemente em fatia pequena; valide o token e o preview.
5. Rode o gate do monorepo na raiz:

```bash
python design/generators/validate.py
python design/generators/gen_tokens.py
python design/generators/preview/build.py --check
cargo fmt --all --check
```

- O cliente consome o token CSS; a exportação CSS vive na branch
  `feat/TAURI-SVELTE-css-export` até entrar na linha principal.
- O `CHANGELOG.md` ativo é o da raiz; os antigos estão em
  `docs/archive/changelogs/`.
- PR para `main`, squash; sem `develop`, `staging` ou `release/*`.
- Nenhum segredo, GPL/AGPL/BUSL ou bypass de DRM.
