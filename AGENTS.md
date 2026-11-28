# AGENTS.md — Velora Audio

Guia para agentes de IA e humanos no monorepo `velora-audio`.

## 1. Workspace

Este repositório é o produto inteiro. `protocol/`, `core/`, `audio/`, `client/`
e `design/` são áreas do mesmo workspace Cargo, não repos independentes.

| Caminho | Papel |
| --- | --- |
| `protocol/` | contrato, schema, fixtures e `FakeDaemon` |
| `core/` | domínio Rust, transporte (`talune-engine-pipe`) e despacho (`talune-engine-dispatch`) |
| `audio/` | `interface/`, WASAPI/cofre em `windows/`, CoreAudio/Keychain em `apple/` |
| `client/` | shell Tauri, UI Svelte, composition root Windows e MacEngine |
| `design/` | tokens, tipografia, cor, movimento e assets |
| `docs/` | ADRs e specs da raiz |
| `scripts/` | ferramentas do monorepo |
| `Cargo.toml` / `Cargo.lock` | workspace e lock únicos |
| `project-map.json` | mapa de responsabilidades e camadas |

`talune-app` é este repositório tornado público: canal de release, updater e `latest.json`.
Os cinco repos antigos estão arquivados no GitHub; não os edite nem tente
checkout de irmãos. Não existe `TALUNE_REPOS_TOKEN` no fluxo atual.

Decisões estruturais: [ADR 0006](docs/adr/0006-monorepo-um-repositorio-uma-tag.md)
e [spec da fusão](docs/specs/2026-11-26-fusao-monorepo.md).

## 2. Ordem de trabalho

1. `protocol/`: nomes, tipos, versão, schema e fixtures.
2. `core/`: regra de domínio, dispatch e transporte.
3. `audio/`: só o que toca o SO.
4. `design/`: token, tipografia, asset e regra de uso.
5. `client/`: shell, UI, composição e empacotamento.

Nunca comece pelo cliente quando a mudança é de contrato, core ou áudio. Nunca
faça fork local de tipo do protocolo. O cliente consome o contrato e os tokens;
não implementa catálogo, auth, fila nem decode.

## 3. Comandos e gate

Do root:

```bash
cargo fmt --all --check
cargo test -p talune-protocol
cargo test -p talune-api -p talune-cli -p talune-engine-dispatch \
  -p talune-engine-pipe -p talune-library -p talune-playback -p talune-player
cargo test -p talune-audio-interface -p talune-audio-linux -p talune-audio-linux-secret -p talune-audio-session -p talune-audio-apple
cargo test -p talune-client
cargo build --release -p talune-client --features custom-protocol
```

Frontend:

```bash
cd client
npm ci
npm run check
npm run test
npm run build
npm run lint:css
```

Design:

```bash
python design/generators/validate.py
python design/generators/gen_tokens.py
python design/generators/preview/build.py --check
```

Build de release é sempre por pacote (`-p`), nunca `--workspace`: a unificação
de features do workspace não pode esconder feature faltante de um consumidor.
`cargo-deny` roda com `deny.toml`; o grafo de camadas roda
`python3 scripts/check-layers.py`.

Windows usa MSVC. O root Linux do `client/engine` só existe na fase 7; no
Linux ele emite `compile_error!` de propósito. macOS usa MacEngine e CoreAudio.
O gate de PR é Linux; Windows/macOS rodam no push da `main` por filtro de
caminho.

## 4. Camadas (R1–R8)

O [ADR 0005](docs/adr/0005-hard-layer-rule-client-vs-rust.md) é vinculante:

- **R1.** A UI não decide. Envia intenção e exibe o que o core devolve.
- **R2.** A UI não infere campo; dado derivado chega tipado do core.
- **R3.** A verdade mora no core; persistência não tem a UI como fonte.
- **R4.** Otimismo é só visual, com prazo, e nunca é persistido.
- **R5.** Um comando Tauri é uma intenção mapeada para um método do wire; os
  comandos locais são declarados. Trava em `client/src-tauri/src/r5.rs`.
- **R6.** Regra que valeria para TV/mobile/outra UI é do core.
- **R7.** Na dúvida, vai para o Rust; mover regra do core para o cliente é
  proibido.
- **R8.** Contrato primeiro; sem campo, o controle aparece desabilitado e nunca
  simulado.

`deny.toml` trava as arestas de domínio, áudio e engine-pipe; o script de
camadas cobre `windows`/`objc2-*` e as arestas de `src-tauri`. O áudio não
depende de UI; o core não conhece UI, janela, device ou ciclo de vida de app.

## 5. Contrato, versão e release

- A wire é `PROTOCOL_MAJOR.PROTOCOL_MINOR` (hoje `1.25`) e vive no
  `protocol/`; é a única fonte de versão de handshake.
- O produto tem uma versão, um [CHANGELOG.md](CHANGELOG.md) e uma tag
  `vX.Y.Z` por release. Não crie tag por área.
- Crate versions podem acompanhar o produto, mas a tag e o CHANGELOG são únicos.
- `main` é trunk; branches curtas; um PR vira um commit por squash.
- Release: push de tag `v*` dispara `.github/workflows/release.yml`, que builda
  Windows e macOS no mesmo SHA e publica no próprio repo com
  `GITHUB_TOKEN`. O updater monta `latest.json` no job `manifest`.
- Nenhum push de tag ou release sem ordem do dono. Não reescreva tag publicada.

## 6. Docs e skills

- A verdade do estado é `core/docs/status.md` e `client/docs/status.md`; se um
  doc antigo divergir, corrija o doc.
- ADR novo em `docs/adr`; spec nova em `docs/specs` ou na área.
- `project-map.json` é atualizado no mesmo commit de mudança estrutural.
- Um `AGENTS.md` na raiz e um por área. As skills ficam só em
  `.agents/skills` na raiz, com o `skills-lock.json` único; não crie cópia por
  área.
- CHANGELOGs antigos estão em `docs/archive/changelogs/`; eles são histórico,
  não fonte ativa.

## 7. Produto e segurança

- UI Svelte 5 sobre Tauri 2 em todos os alvos, com WebView do sistema. Sem
  Electron, Chromium embutido, Node no runtime ou SSR.
- Rust no contrato, core, transporte, áudio, shell e ferramentas.
- Windows: `windows-rs`, WASAPI e toolchain MSVC. Apple: CoreAudio/Keychain e
  MacEngine. Linux: ALSA em `audio/linux` (PipeWire/WirePlumber no shared,
  `hw` no exclusivo), cofre Secret Service, root `taluned-win` com Unix
  socket e shell Linux via `UnixConnector`; falta empacotar e o watcher de
  dispositivo ao vivo.
- Nenhum segredo em commit, log, fixture, doc ou issue. Token, JWT,
  `device_code` e URL assinada nunca cruzam para o WebView.
- Nenhum bypass de DRM. Nenhum código GPL/AGPL/BUSL no produto. MPL-2.0 é
  exceção rastreada em `deny.toml`.
- Não copie código de `labs/` sem checar licença; `labs/` fica fora do
  monorepo.

## 8. Review

- Leia o diff, a spec e o status da área.
- Confirme que o gate local passou e que não há path de repo irmão.
- Confirme que a mudança respeita R1–R8, o contrato e o CHANGELOG único.
- Em dúvida, mova a regra para o Rust; não a esconda na UI.
