# Fase F — Fundação Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fechar a fundação do Talune-GPUI: tokens completos, settings persistentes, i18n, GPU com retry e pacote Nix — sobre o shell da Fase V e os crates já portados.

**Architecture:** Crates já existem (model/platform/tidal/engine/audio-out/library). Esta fase é só app: `theme/tokens` completo, `settings` (JSON atômico via `talune-platform`), `i18n` (pt-BR/en/es), `gpu` (DRI_PRIME + retry + `GpuSpecs`) e página Ajustes na shell.

**Tech Stack:** Rust 2024, gpui-kit =0.11.0, Nix flake herdado.

**Spec:** [2026-12-11-talune-gpui-design.md](../specs/2026-12-11-talune-gpui-design.md) § Fase F

## Global Constraints

- Tokens são contrato: fonte é `talune-app/client/src/styles/tokens.css` (todas as `--tl-color-*`, `--tl-size-*`, `--tl-radius-*`, `--tl-space-*`).
- Orquestração: ember-1.1 `#max` padrão; spark-1.3-contributor `#xhigh` só no retry de GPU e na revisão final. Orquestrador roda o gate.
- Nada de rede nova nesta fase; sessão/áudio da Fase P já existem e não regredem.
- Commits em português, um por tarefa.

## Review Focus

- `DRI_PRIME` do usuário nunca é sobrescrito (teste puro em `gpu::discrete_gpu_env`).
- settings.json corrompido cai para default sem panic e sem apagar o arquivo.
- Troca de idioma muda sidebar/busca sem reiniciar.
- Retry de janela acontece no máximo 1 vez e avisa no log.
- `nix build` produz `result/bin/talune`.

---

### Task 1: Tokens completos

**Files:** Modify `crates/app/src/theme/tokens.rs`, `crates/app/src/theme/mod.rs`
**Produces:** `color::{DANGER, GLASS, SCRIM, QUALITY_*}`, `size::{RADIUS_PILL, RADIUS_LG/MD/SM/XL, PAGE_PADDING, PLAYER_BLUR, QUEUE_PANEL}`, `space::*`.

- [ ] Teste falhando com todos os valores do CSS → implementar → gate → commit `feat: tokens completos do CSS do Talune`

### Task 2: Settings + i18n

**Files:** Create `crates/app/src/settings.rs`; Modify `crates/app/src/i18n.rs`, `crates/app/src/main.rs`, `crates/app/src/shell/mod.rs`
**Produces:** `Settings { prefer_discrete_gpu: bool, locale: Locale, ui_scale: f32 }` com `load(AppDirs)`/`save()` atômico; `i18n::strings(locale)` para rail/busca/entrar.

- [ ] Testes: roundtrip, JSON corrompido → default, locale muda strings → implementar → gate → commit `feat: settings persistentes e i18n pt/en/es`

### Task 3: GPU retry + GpuSpecs + Ajustes

**Files:** Modify `crates/app/src/gpu.rs`, `crates/app/src/main.rs`, `crates/app/src/shell/mod.rs`; Create `docs/gpu.md`
**Produces:** abertura de janela com 1 retry sem `DRI_PRIME` em falha; página Ajustes com GPU detectada (`GpuSpecs`), toggle de GPU dedicada e seletor de idioma gravando settings.

- [ ] Teste do retry puro (decisão sem janela) → implementar → gate + janela Wayland → commit `feat: gpu com retry, GpuSpecs e página de ajustes`

### Task 4: Pacote e revisão final

- [ ] `nix build` verde e `result/bin/talune --play 1 1` responde sem sessão.
- [ ] Revisão spark-contributor `#xhigh` do diff da fase; fixes; gate; commit `docs: fase F entregue`
