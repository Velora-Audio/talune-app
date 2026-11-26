# Contributing — monorepo

1. Leia [AGENTS.md](AGENTS.md) e o [ADR 0005](docs/adr/0005-hard-layer-rule-client-vs-rust.md).
2. Verifique o estado real em `core/docs/status.md` e `client/docs/status.md`.
3. Abra uma branch curta: `feat/...`, `fix/...`, `docs/...`, `test/...`,
   `refactor/...`, `chore/...`, `ci/...`, `build/...` ou `perf/...`.
4. Faça a mudança na ordem do contrato: `protocol/` → `core/` → `audio/` →
   `design/` → `client/`.
5. Rode o gate local. Um PR vira **um commit** em `main` (squash).
6. Atualize o [CHANGELOG.md](CHANGELOG.md) único quando a mudança for de
   produto.

## Gate local

```bash
cargo fmt --all --check
cargo test -p talune-protocol
cargo test -p talune-api -p talune-cli -p talune-engine-dispatch \
  -p talune-engine-pipe -p talune-library -p talune-playback -p talune-player
cargo test -p talune-audio-interface -p talune-audio-linux -p talune-audio-linux-secret -p talune-audio-session -p talune-audio-apple
cargo test -p talune-client

cd client
npm ci
npm run check
npm run test
npm run build
npm run lint:css
```

No Linux, `talune-client` exige as libs Tauri (`webkit2gtk-4.1`, GTK 3,
libsoup 3, librsvg e appindicator). O `client/engine` no Linux só entra na fase
7; no Windows/macOS o gate é nativo.

## Fluxo

- Trunk-based: `main` e branches curtas. `develop`, `staging` e `release/*`
  foram aposentados.
- CI roda em PR (Linux) e em push na `main` (Windows/macOS por filtro de
  caminho). O merge é bloqueado se o PR estiver vermelho.
- Release é uma tag `vX.Y.Z` na `main`; o workflow publica no `talune-app`.
- Não commite nem faça push direto em `main`.
- Conventional Commits; nada de `--no-verify`.
- Não reescreva tag publicada.
- CHANGELOG único na raiz; os antigos estão em `docs/archive/changelogs/`.

## Licença e segredo

- Proprietária. Nenhum código GPL/AGPL/BUSL no produto.
- Nenhum segredo em código, log, fixture, doc ou issue.
- `TALUNE_RELEASE_TOKEN` é o único PAT de publicação, usado só pelo
  `release.yml` para escrever no `talune-app`.
