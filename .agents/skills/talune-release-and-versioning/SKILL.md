---
name: talune-release-and-versioning
description: Fluxo de desenvolvimento, versão, branch e release do Talune. Use antes de abrir branch, bumpar versão, mexer em pipeline, mergear develop/staging/main ou preparar tag dos cinco repos.
---

# Desenvolvimento e versionamento do Talune

## 1. Escopo

Vale para a raiz `velora-audio` e os cinco repos de produto:
`talune-protocol`, `talune-core`, `talune-audio`, `talune-design` e
`talune-client`. A fonte normativa continua sendo o ADR 0003 da raiz; esta
skill é o roteiro operacional.

## 2. Ordem de mudança

1. `talune-protocol`: spec, tipo, fixture e teste.
2. `talune-core`: domínio e transporte.
3. `talune-audio`: áudio de sistema operacional.
4. `talune-design`: token e asset.
5. `talune-client`: shell, UI e composition root.

Nunca comece pelo cliente quando a mudança é de contrato, core ou áudio.

## 3. Duas linhas de versão

| Linha | Onde | Formato | Tag |
| --- | --- | --- | --- |
| Wire | `talune-protocol` (`PROTOCOL_MAJOR`/`MINOR`) | `MAJOR.MINOR` | `vMAJOR.MINOR.0` |
| Artefato | manifesto de cada repo | `MAJOR.MINOR.PATCH` | `vMAJOR.MINOR.PATCH` |

- A wire não tem PATCH. Campo opcional, método, evento ou capability nova sobe
  MINOR; remoção ou mudança de semântica sobe MAJOR.
- O crate do protocolo acompanha o artefato, não a wire. Em 1.0.0 do produto:
  wire 1.23, crate 1.0.0, tag do protocolo `v1.23.0`.
- Os demais repos usam `v1.0.0` quando o artefato é 1.0.0.
- Tag só existe com entrada `## [X.Y.Z]` no CHANGELOG, com data e versão do
  crate no protocolo.
- Só o dono cria, move ou apaga tag; agente não declara 1.0.0 sozinho. Esta
  skill registra a decisão do dono.

## 4. Branches

| Branch | Papel | Origem | Destino | CI |
| --- | --- | --- | --- | --- |
| main | produção | staging, release ou hotfix | tag | sim |
| staging | pré-release | develop ou release | main | não |
| develop | integração | feat, fix, docs | staging | não |
| release/x.y.z | estabilização | develop | staging e main | não |
| feat, fix, docs e afins | trabalho curto | develop | develop | não |
| hotfix/* | urgente | main | main e develop | não |

- Pipeline de build e teste roda somente em `push` na `main`. PR, develop,
  staging, release e feature não disparam CI.
- O gate local é obrigatório antes de qualquer merge: fmt, clippy, test, build
  release, `svelte-check`, `vitest`, `lint:css` e `npm run build`.
- Branch mergeada é apagada.
- Não reescreva branch publicada; não use `--no-verify`.

## 5. Checklist de release 1.0

1. `git fetch --all --prune` e `git pull --rebase` nos cinco repos.
2. Gate completo por repo, na ordem protocolo, core, áudio, design e cliente.
3. Spec aprovada para qualquer mudança de wire; fixtures e `FakeDaemon`
   atualizados.
4. Bump do artefato no manifesto; no protocolo, wire e crate separados.
5. `CHANGELOG.md`: mover `[Unreleased]` para `[X.Y.Z] - AAAA-MM-DD`; deixar
   `[Unreleased]` vazio no topo.
6. ADR 0003 da raiz: atualizar a tabela wire e artefato e o estado das tags.
7. `skills-lock.json` da raiz e dos repos que tiverem pack local: hash
   atualizado no mesmo commit.
8. Commit atômico por repo; Conventional Commits.
9. Merge `release/x.y.z` em `develop`, depois `staging`, depois `main`.
10. Push na `main` dispara o CI; aguardar verde.
11. Só o dono cria as tags, na ordem protocolo, core, áudio, design e cliente,
    depois do CI verde.
12. Tag do protocolo nomeia a wire; as demais nomeiam o artefato.

## 6. Pipeline

- `.github/workflows/ci.yml`: `on: push: branches: [main]`, sem
  `pull_request`, sem `develop`.
- `branch-name.yml` não existe: nome de branch é regra local e desta skill.
- O workflow de release macOS (`release-macos.yml`) só roda por
  `workflow_dispatch` na `main`; tag não dispara build. O DMG sai como artifact
  e o anexo ao release é manual.
- Não conceda permissão ampla nem segredo novo sem revisão.
- Não rode pipeline em branch de feature para testar; rode o gate local.

## 7. Comandos

```powershell
# protocolo e core
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release

# áudio Windows
cd talune-audio
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release

# cliente
cd talune-client
npm ci
npm run check
npm run test
npm run lint:css
npm run build
cd src-tauri
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

O áudio Apple e o build macOS exigem macOS; use
`talune-client/scripts/build-mac.sh`.

## 8. Erros que bloqueiam

- Tag sem entrada no CHANGELOG ou entrada sem tag.
- Tag do protocolo diferente de `PROTOCOL_MAJOR` e `PROTOCOL_MINOR`.
- Manifesto e tabela do ADR 0003 divergentes.
- `skills-lock.json` sem bater com `.agents/skills`.
- CI vermelho na main.
- Segredo, token, URL assinada ou artefato de build no commit.
- Push direto em main sem passar por staging ou release e sem CI verde.

## 9. Lock desta skill

Pack local da raiz. A entrada em `skills-lock.json` usa `source`
`./.agents/skills/talune-release-and-versioning`, `sourceType` `local`,
`skillPath` `SKILL.md` e `computedHash` com o SHA-256 dos bytes deste arquivo,
em hexadecimal minúsculo. O `.gitattributes` força `eol=lf`.

```powershell
sha256sum .agents/skills/talune-release-and-versioning/SKILL.md
```
