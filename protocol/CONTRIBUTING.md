# Contributing — protocol

1. Leia [AGENTS.md](AGENTS.md) e o ADR 0005 da raiz.
2. Verifique `docs/status.md` e a spec da wire.
3. Contrato primeiro: tipo, fixture, schema e `PROTOCOL_MAJOR`/`MINOR`.
4. Implemente em fatia pequena; rode o gate na raiz do monorepo:

```bash
cargo fmt --all --check
cargo clippy -p talune-protocol --all-targets -- -D warnings
cargo test -p talune-protocol
cargo test -p talune-protocol --features fake
python protocol/scripts/validate_fixtures.py
```

- O `CHANGELOG.md` ativo é o da raiz; os antigos estão em
  `docs/archive/changelogs/`.
- PR para `main`, squash; sem `develop`, `staging` ou `release/*`.
- O lock de skills é único na raiz; não mantenha cópia por área.
- Nenhum segredo, GPL/AGPL/BUSL ou bypass de DRM.
