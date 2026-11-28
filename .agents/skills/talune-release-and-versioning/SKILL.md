---
name: talune-release-and-versioning
description: Fluxo trunk-based, versão de produto, tag única e release do monorepo Talune. Use antes de abrir branch, bump de versão, mexer no CI ou preparar tag.
---

# Desenvolvimento e versionamento do Talune

## 1. Escopo

Vale para o monorepo `velora-audio`: `protocol/`, `core/`, `audio/`,
`design/` e `client/`. A fonte normativa é o ADR 0006; o ADR 0003 continua
valendo para a wire.

## 2. Ordem de mudança

1. `protocol/`: spec, tipo, fixture e teste.
2. `core/`: domínio, despacho e transporte.
3. `audio/`: áudio de sistema operacional.
4. `design/`: token e asset.
5. `client/`: shell, UI e composition root.

Nunca comece pelo cliente quando a mudança é de contrato, core ou áudio.

## 3. Duas linhas de versão

| Linha | Onde | Formato | Tag |
| --- | --- | --- | --- |
| Wire | `protocol/src/lib.rs` (`PROTOCOL_MAJOR`/`MINOR`) | `MAJOR.MINOR` | não tem tag própria |
| Produto | `Cargo.toml`/manifests + `CHANGELOG.md` | `MAJOR.MINOR.PATCH` | `vX.Y.Z` |

- A wire não tem PATCH. Campo opcional, método, evento ou capability nova sobe
  MINOR; remoção ou mudança de semântica sobe MAJOR.
- O produto tem **uma tag** `vX.Y.Z` por release. Não crie tag por área.
- O crate do protocolo pode acompanhar o produto; a wire é independente.
- Só o dono cria, move ou apaga tag; agente não declara release sozinho.

## 4. Branches

- Trunk-based: `main` e branches curtas. `develop`, `staging` e `release/*`
  foram aposentados.
- PR para `main`; um PR vira um commit por squash. Não commite nem faça push
  direto em `main`.
- CI roda em PR (Linux) e em push na `main` (Windows/macOS por filtro de
  caminho).
- Branch mergeada é apagada. Não reescreva branch publicada; não use
  `--no-verify`.

## 5. Checklist de release

1. `git fetch --all --prune` e `git pull --rebase` na `main`.
2. Gate completo na raiz:

```bash
cargo fmt --all --check
cargo test -p talune-protocol
cargo test -p talune-api -p talune-cli -p talune-engine-dispatch \
  -p talune-engine-pipe -p talune-library -p talune-playback -p talune-player
cargo test -p talune-audio-interface -p talune-audio-apple
cargo test -p talune-client
cd client && npm ci && npm run check && npm run test && npm run build && npm run lint:css
```

3. Spec aprovada para qualquer mudança de wire; fixtures e `FakeDaemon`
   atualizados; `python protocol/scripts/validate_fixtures.py`.
4. Bump do produto nos manifests e no `Cargo.lock` (um lock só).
5. `CHANGELOG.md` único: mover `[Unreleased]` para `[X.Y.Z] - AAAA-MM-DD` e
   deixar `[Unreleased]` vazio no topo.
6. `project-map.json` atualizado no mesmo commit de mudança estrutural.
7. PR, review e CI verdes; squash em `main`.
8. Só o dono cria a tag `vX.Y.Z` na `main`.
9. A tag dispara `.github/workflows/release.yml`: Windows e macOS no mesmo SHA,
   publicação no `talune-app` com `TALUNE_RELEASE_TOKEN`, `latest.json` no job
   `manifest`.

## 6. Pipeline

- `.github/workflows/ci.yml`: PR (Linux) e push `main` (Windows/macOS por
  filtro de caminho).
- `.github/workflows/release.yml`: tag `v*` (ou dispatch com a tag); sem
  `TALUNE_REPOS_TOKEN`, sem `*_REF`.
- O gate local é obrigatório antes do merge; não dependa de pipeline em branch
  de feature.
- Não conceda permissão ampla nem segredo novo sem revisão.

## 7. Comandos

```bash
# contrato e core
cargo fmt --all --check
cargo clippy -p talune-protocol --all-targets -- -D warnings
cargo clippy -p talune-api -p talune-cli -p talune-engine-dispatch \
  -p talune-engine-pipe -p talune-library -p talune-playback -p talune-player \
  --all-targets -- -D warnings
cargo test -p talune-protocol
cargo test -p talune-api -p talune-cli -p talune-engine-dispatch \
  -p talune-engine-pipe -p talune-library -p talune-playback -p talune-player

# áudio
cargo test -p talune-audio-interface -p talune-audio-apple
cargo build --release -p talune-audio-sidecar

# cliente
cd client
npm ci
npm run check
npm run test
npm run lint:css
npm run build
cargo fmt --all --check
cargo clippy -p talune-client --all-targets -- -D warnings
cargo test -p talune-client
cargo build --release -p talune-client
```

O áudio Apple e o build macOS exigem macOS; o root Linux é a fase 7.
