# Fase V — Paridade Visual Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Shell do Talune em GPUI+GPUI-KIT com dados falsos, visual 1:1 (ou muito perto) do Svelte/CSS atual, rodando no Wayland híbrido do autor.

**Architecture:** Crate único `app` nesta fase (split em crates é a Fase F). `theme` traduz os tokens `--tl-*` do Talune; `shell` compõe sidebar (240px) + topbar (56px) + conteúdo + player bar (88px) em flex, como a grid `.casca` do `App.svelte`.

**Tech Stack:** Rust 2024, `gpui-kit =0.11.0` (fixa `gpui-pre 0.3.14`), Geist estática do TidalGPUI, Nix flake herdado do molde.

**Spec:** [2026-12-11-talune-gpui-design.md](../specs/2026-12-11-talune-gpui-design.md)

## Global Constraints

- Visual é contrato: tokens de `/home/gusmunix/Developer/Velora Audio/talune-app/client/src/styles/tokens.css` — accent `#33FFEE`, background `#000000`, surface `#18181B`, surface-raised `#242429`, text-muted `#787887`, radius-art `4px`, rail `240px`, top-bar `56px`, player-bar `88px`, cover-player `52px`, cover-row `40px`.
- Fonte Geist (estática, TidalGPUI `crates/app/assets/fonts/`), nunca Hanken.
- Nada de rede, login ou áudio nesta fase: dados falsos em `fake.rs`.
- Orquestração: ember-1.1 `#max` padrão; spark-1.3-contributor `#xhigh` só no impasse/revisão final. Orquestrador roda o gate.
- Commits em português, um por tarefa.

## Review Focus

- Wayland híbrido: janela abre na Iris Xe sem erro de superfície — provado por log `gpui_wgpu::wgpu_context`.
- Texto Geist com pesos distintos (400/500/600/700) — provado lendo a família do TTF, não por olho.
- Lista de faixas falsa com 1.000 itens sem travar scroll — `uniform_list`, nunca 1.000 filhos.
- Player bar sempre visível e com 88px em qualquer tamanho de janela.
- Sem texto do TIDAL (marca é Talune).

---

### Task 1: Workspace, git e janela vazia

**Files:**
- Create: `Cargo.toml`, `rust-toolchain.toml`, `crates/app/Cargo.toml`, `crates/app/src/main.rs`, `scripts/check.sh`, `.gitignore`
- Test: `crates/app/src/theme.rs` (teste da família da fonte)

**Interfaces:**
- Produces: `fn main()` que abre janela 1280×800 com fundo `#000000`; `theme::init(cx: &mut App)`.

- [ ] **Step 1: Teste falhando da fonte** — `font_family_is_geist` lê os bytes do TTF com `ttf-parser` e assert `family == "Geist"`.
- [ ] **Step 2: Rodar** `cargo test -p talune-app font_family` — FAIL (sem fonte).
- [ ] **Step 3: Implementar** workspace + `theme::init` registrando Geist-Regular/Medium/SemiBold/Bold e `gpui_kit::init` antes da janela (molde `TidalGPUI/source/crates/app/src/main.rs:124`).
- [ ] **Step 4: Rodar** `cargo test -p talune-app` — PASS; `cargo run` abre janela preta.
- [ ] **Step 5: Commit** `feat: workspace e janela vazia com Geist`

### Task 2: Tokens do Talune e shell (sidebar + topbar)

**Files:**
- Create: `crates/app/src/theme/tokens.rs`, `crates/app/src/shell/mod.rs`, `crates/app/src/shell/sidebar.rs`, `crates/app/src/shell/top_bar.rs`
- Test: `crates/app/src/theme/tokens.rs` (valores exatos do CSS)

**Interfaces:**
- Consumes: `theme::init` (Task 1).
- Produces: `Shell` (entidade raiz), `tokens::color::*`, `tokens::size::{RAIL, TOP_BAR, PLAYER_BAR}`.

- [ ] **Step 1: Teste falhando de token** — assert `color::ACCENT == 0x33FFEEFF`, `size::RAIL == 240.0`, `size::PLAYER_BAR == 88.0`.
- [ ] **Step 2: Rodar** — FAIL.
- [ ] **Step 3: Implementar** tokens (hex do `tokens.css`) + sidebar 240px (`surface` #18181B, linhas 40px, item ativo `overlay-selected`) + topbar 56px com busca falsa.
- [ ] **Step 4: Rodar** testes PASS; conferir por screenshot headless vs `Sidebar.svelte`.
- [ ] **Step 5: Commit** `feat: tokens do Talune e shell com sidebar e topbar`

### Task 3: Home com trilhos e player bar (dados falsos)

**Files:**
- Create: `crates/app/src/fake.rs`, `crates/app/src/shell/home.rs`, `crates/app/src/shell/player_bar.rs`
- Test: `crates/app/src/fake.rs` (contagens e ids estáveis)

**Interfaces:**
- Consumes: `Shell`, tokens (Task 2).
- Produces: `fake::home() -> Vec<Rail>`, `Rail { title, cards }`, player bar de 88px com capa 52px, progresso e controles (sem áudio).

- [ ] **Step 1: Teste falhando** — `fake::home()` devolve ≥3 trilhos, ids únicos e estáveis entre chamadas.
- [ ] **Step 2: Rodar** — FAIL.
- [ ] **Step 3: Implementar** trilhos horizontais (cards radius 4px), grade de faixas com `uniform_list` (1.000 itens falsos) e player bar (blur/tint `#1A1B1E`, pill de qualidade LOSSLESS).
- [ ] **Step 4: Rodar** testes PASS + `timeout 8 cargo run` sem panic; fps no log.
- [ ] **Step 5: Commit** `feat: home com trilhos falsos e player bar`

### Task 4: Gate e revisão final

**Files:**
- Modify: `CHANGELOG.md` (criar), `docs/superpowers/specs/2026-12-11-talune-gpui-design.md` (status)

- [ ] **Step 1:** `./scripts/check.sh` (fmt + clippy + test) verde.
- [ ] **Step 2:** Revisão spark-1.3-contributor `#xhigh` sobre o diff: paridade visual vs Svelte, APIs inventadas, estado em render.
- [ ] **Step 3:** Corrigir achados Critical/Important; re-rodar gate.
- [ ] **Step 4: Commit** `docs: fase V entregue e gate verde`
