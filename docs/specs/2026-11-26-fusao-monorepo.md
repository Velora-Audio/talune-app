# Spec — Fusão em monorepo (ADR 0006)

Atualizada em 2026-11-26. Execução por
[scripts/consolidate-monorepo.sh](../../scripts/consolidate-monorepo.sh). Se
código e documento divergirem, o código vence: corrija o documento.

## 1. Layout destino

```
velora-audio/                 (base: meta-raiz atual)
├── protocol/                ← talune-protocol
├── core/                    ← talune-core (crates/ preservado)
├── audio/                   ← talune-audio (interface/, windows/, apple/)
├── client/                  ← talune-client (src/, src-tauri/, engine/)
├── design/                  ← talune-design (tokens/, generators/, assets/)
├── docs/                    ← ADRs e specs da raiz (já existentes)
├── project-map.json         ← reescrito no commit da fusão
└── Cargo.toml               ← workspace único (fase 3)
```

`talune-app` fica fora: canal público de releases e do updater.

## 2. Fases

### Fase 0 — Decisões e artefatos (este documento)

1. ADR 0006 aceito em 2026-11-26; migração aprovada pelo dono.
2. `develop`/`staging` de cada repo alinhadas ou deliberadamente ignoradas: a
   fusão parte de cada `develop`, a ponta de integração dos cinco repos.
   `main` não é usada: em `design` está 41 commits atrás e não contém tokens,
   fontes, geradores nem assets atuais; em `client` tem 6 commits de metadata
   de release (`v1.2.0`), preservados na tag `client-v1.2.0` e no repo antigo.
3. Árvores de trabalho limpas nos cinco repos. WIP não versionado que não
   esteja em `develop` (por exemplo, `design/generators/gen_css.py`, da branch
   `feat/TAURI-SVELTE-css-export`) fica fora da fusão.
4. `git-filter-repo` instalado.

### Fase 1 — Fusão com histórico (script, dry-run local)

Para cada repo, na ordem protocol, core, audio, client, design:

1. Clonar `talune-<repo>` a partir do clone local, no branch `develop`.
2. `git filter-repo --to-subdirectory-filter <dir> --tag-rename '':'<dir>-'`.
   As tags viram `protocol-v1.25.0`, `core-v1.1.0`, etc.; histórico, autores e
   datas preservados.
3. Na base `velora-audio`, branch `feat/monorepo`:
   `git merge --allow-unrelated-histories <repo>/develop`.
   Zero conflito esperado: os diretórios não se sobrepõem.
4. O script copia para o primeiro commit do candidato o ADR 0006, esta spec,
   o próprio script e o `CHANGELOG.md` que ainda estão na árvore de trabalho
   da meta; a `main` da meta não é tocada.

Critérios de aceite da fase: número de commits preservado por repo contra
`develop`; tags prefixadas sem colisão; `git log --follow` atravessa a fusão.

### Fase 2 — Remapeio de paths (commit único, só mecânica)

| Arquivo | De | Para |
| --- | --- | --- |
| `core/Cargo.toml` | `path = "../talune-protocol"` | `path = "../protocol"` |
| `client/src-tauri/Cargo.toml` | `../../talune-protocol`, `../../talune-core/crates/...` | `../../protocol`, `../../core/crates/...` |
| `client/engine/Cargo.toml` | `../../talune-core/...`, `../../talune-protocol`, `../../talune-audio/...` | `../../core/...`, `../../protocol`, `../../audio/...` |
| `client/scripts/sync-tokens.mjs` | default `../talune-design` | `../design` |
| `client/src-tauri/src/engine.rs` | `../../../talune-protocol/fixtures/...` | `../../../protocol/fixtures/...` |
| `core/crates/talune-player/tests/player.rs` | `../../../../talune-protocol/fixtures/...` | `../../../../protocol/fixtures/...` |
| `core/crates/talune-player/tests/payload.rs` | `../../../../talune-protocol/fixtures/...` | `../../../../protocol/fixtures/...` |
| `project-map.json` | `repos[].path` e paths `talune-<repo>/...` | `core`, `client`, `audio`, `protocol`, `design` e paths do monorepo |

Depois do `sed`, o script roda `cargo fmt` nos workspaces de `core`,
`client/src-tauri` e `client/engine`: o path mais curto muda a quebra de
linha de alguns `include_str!`, e o gate de `fmt` precisa continuar verde.
Nada mais muda neste commit: sem renomear crates, sem unificar workspaces,
sem mexer em `taluned-win`.

### Fase 3 — Workspace único

1. `Cargo.toml` raiz com `members` dos quatro blocos; `apple/` deixa de ser
   workspace separado: `talune-audio-apple` vira crate com
   `[target.'cfg(target_os = "macos")'.dependencies]`.
2. Um `Cargo.lock`; comparar as versões resolvidas contra os quatro antigos.
3. Build de release por pacote (`cargo build --release -p <crate>`), nunca
   `--workspace`. No `talune-client`, inclua `--features custom-protocol` (ou
   use `npx tauri build`); sem isso o Tauri usa `devUrl` e o release tenta
   `localhost:1420`.
4. Critério de aceite: o gate local atual passa idêntico, por pacote, no
   Linux (e MSVC no Windows depois do spike S1).

Resultado (2026-11-26): `Cargo.toml` raiz com os 15 membros; `core/Cargo.toml`,
`audio/Cargo.toml` e `audio/apple/Cargo.toml` removidos; `rust-toolchain.toml`
e `[profile.release]` movidos para a raiz; um `Cargo.lock`. O lock unificado
foi comparado com os seis antigos: as diferenças são patch/minor, com
`rusty_aac` pinado em 2.0.1 para preservar o decode e `defmt` deixando de ser
necessário. Gate Linux: 1164 testes de biblioteca + 182 do client; release
por pacote (`-p`) validado no Linux e cross-check Windows GNU verde.

### Fase 4 — CI consolidado

1. Um `ci.yml`: `pull_request` (job Linux: fmt, clippy, test, frontend,
   `cargo-deny`, fixtures, tokens) e `push` na `main` (acrescenta jobs
   Windows e macOS por filtro de caminho).
2. `paths-filter` por job: `audio/windows/**`, `audio/apple/**`,
   `client/src-tauri/**`, `core/**`, `protocol/**`.
3. `release.yml` disparado por tag `v*`: Windows e macOS a partir do mesmo
   SHA; fim das entradas `*_REF` e do `TALUNE_REPOS_TOKEN`; publicação no
   `talune-app` com o token de release.
4. Cross-checks do core: Android no Linux e iOS no macOS. O iOS ficou no
   runner macOS porque o `ring` compila C com `clang -arch`, que o Ubuntu não
   aceita; a mitigação do ADR 0002 roda nos dois runners.

Resultado (2026-11-26): workflows por repo removidos; `ci.yml` e `release.yml`
na raiz. O CI tem jobs `meta`, `changes`, `linux`, `deny`, `windows` e `macos`;
o release dispara por tag `v*`, usa `TALUNE_RELEASE_TOKEN` só para publicar no
`talune-app` e tem um job `manifest` que remonta o `latest.json`. O CI foi
validado com `actionlint` e o `cargo-deny` local passou com as licenças.

### Fase 5 — Enforcement de camada no workspace

1. `cargo-deny` bans: domínio (`core/crates/talune-api`, `player`, `library`,
   `playback`) só como dependência de dispatch, root, cli e core; `talune-audio-*`
   só do root e do áudio; `windows`/`objc2-*` só do áudio, root e `src-tauri`;
   `src-tauri` só de protocol, engine-pipe e root.
2. `cargo-deny` licenses: lista de permitidas; GPL/AGPL/BUSL proibidas; MPL-2.0
   como exceção rastreada (ADR 0014 do core).
3. Teste R5: `commands.rs` do shell contra os `methods::*` do protocolo, 1:1.
4. `boundary.test.ts` e `lint:css` seguem como estão no client.

Resultado (2026-11-26): `deny.toml` com licenças (MPL-2.0 como exceção
rastreada), bans com `wrappers` para domínio, áudio e engine-pipe; o grafo de
camadas de `windows`/`objc2-*` e as arestas de `src-tauri` ficam em
`scripts/check-layers.py`. O teste R5 vive em `client/src-tauri/src/r5.rs` e
trava um método por comando (ou comando local declarado). `cargo deny`, o
script de camadas, `boundary.test.ts`, `lint:css` e os 184 testes do client
passam.

### Fase 6 — Sanitização de docs (passada única)

1. `core/docs`: `route.md`, `system.md`, `product.md` e `CONTRIBUTING.md`
   divergem do `status.md`; `status.md` vence. Dispatch implementado, client
   existente, wire única por `PROTOCOL_MAJOR/MINOR`.
2. `design/docs`: README de fonts, CONTRIBUTING, README de exportação CSS.
3. `client/docs`: `route.md` duplica item e chama telas de placeholder contra
   o `status.md`.
4. `project-map.json`: revisão final do mapa já reescrito na fase 2 (paths do
   monorepo).
5. Um `AGENTS.md` na raiz + um por área (`core/`, `client/`, `audio/`);
   uma cópia de `.agents/skills` com um `skills-lock.json`.
6. Gitflow aposentado: trunk-based, branches curtas, squash para `main`.
   CHANGELOG único.

Resultado (2026-11-26): README/AGENTS/CONTRIBUTING da raiz reescritos para o
monorepo; `core/docs` alinhado ao `status.md`; `client/docs/route.md` sem a
lista duplicada de placeholders; docs de `audio/`, `protocol/` e `design/`
atualizados; CHANGELOGs antigos em `docs/archive/changelogs/`; uma única
biblioteca `.agents/skills` na raiz com 55 packs e o lock correspondente.

### Fase 7 — Linux (foco seguinte, depois da fusão)

1. `audio/linux/`: backend sobre a `interface/` portátil (PipeWire ou ALSA;
   decisão por spike com medição de latência).
2. Servidor Unix socket no áudio (contrato já desenhado em
   `protocol/docs/specs/transport-ipc.md`) e cliente no `engine-pipe`.
3. Cofre: Secret Service (libsecret) atrás do `SecretStore`.
4. Root Linux no `client/engine` com o módulo `linux.rs`.
5. Empacotamento: Flatpak adiante; `.deb`/binário antes se Flatpak exigir
   runtime.

Resultado 7.1 (2026-11-26): backend `talune-audio-linux` em `audio/linux/` com
ALSA `default` roteado por PipeWire/WirePlumber no compartilhado e `hw` direto
no exclusivo/bit-perfect; mapa de formatos, fallback e descoberta de placas.
4 testes verdes e smoke test ignorado (abriu o default do PipeWire e escreveu
silêncio). Fase 7.2: servidor de sessão extraído para `talune-audio-session`
(31 testes) e `UnixConnector` no `talune-engine-pipe` em
`$XDG_RUNTIME_DIR/talune-<uid>.sock` (teste real de socket). Fase 7.3: root
Linux em `client/engine/src/linux.rs` com Unix socket 0600 e `LinuxFactory`;
cofre Secret Service em `audio/linux/secret` com roundtrip real; smoke do
`Hello` e do cofre passou. Fase 7.4: shell Linux em `client/src-tauri` usa
`UnixConnector`, spawna o `taluned-win` irmão e encaminha eventos; `clippy` e
184 testes do client verdes. Pendentes: empacotamento, troca de dispositivo ao
vivo e PipeWire nativo.

## 3. Invariantes durante a migração

- Nenhum push para remoto sem ordem do dono; a fusão é validada localmente
  primeiro (dry-run) e o push é o único passo destrutivo externo.
- Os cinco repos antigos são arquivados, não apagados.
- Nenhuma tag publicada é reescrita; as tags prefixadas são novas.
- `talune-app` não é tocado.
