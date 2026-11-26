# Contributing — core

1. Leia [AGENTS.md](AGENTS.md) e o ADR 0005 da raiz.
2. Verifique `docs/status.md`; ele vence `route.md`/`system.md`.
3. Mudança de contrato começa em `protocol/`; depois venha para `core/`.
4. Implemente em fatia pequena, com teste.
5. Rode o gate do monorepo na raiz:

```bash
cargo fmt --all --check
cargo clippy -p talune-api -p talune-cli -p talune-engine-dispatch \
  -p talune-engine-pipe -p talune-library -p talune-playback -p talune-player \
  --all-targets -- -D warnings
cargo test -p talune-api -p talune-cli -p talune-engine-dispatch \
  -p talune-engine-pipe -p talune-library -p talune-playback -p talune-player
```

- Use `cargo build --release -p <crate>`, nunca `--workspace`.
- O `CHANGELOG.md` ativo é o da raiz; os antigos estão em
  `docs/archive/changelogs/`.
- PR para `main`, squash; sem `develop`, `staging` ou `release/*`.
- Nenhum segredo, GPL/AGPL/BUSL ou bypass de DRM.
