# Task 1 — Quality governor — report
(Canonical path `.superpowers/sdd/2026-12-28-video-settings/reports/task-1-report.md`
blocked by sandbox: outside writable workspace. Orchestrator: please move this file there.)

Status: DONE (com ressalvas de ambiente, ver Concerns).

## O que mudou
- Criado `crates/app/src/video_quality.rs`: `LADDER = [1280, 750, 640, 320]`,
  `Decision::{Keep,StepDown,GiveUp}`, `Governor::new/observe/tier/pixels/show_all_frames`,
  `start_tier`, `load_tier`/`save_tier` (ficheiro `video_tier`, TTL 7 dias por mtime).
  Regra: EMA alpha 0.2 (primeira observação funda a média) vs orçamento
  `1000/effective_fps`; 30 lentas seguidas → `StepDown` (`GiveUp` no último nível,
  que mantém o nível); média ≤ orçamento zera a sequência.
- `crates/app/src/main.rs`: +1 linha (`mod video_quality;`).
- Commit `4a47c75` — `feat(video): governor de qualidade da capa animada`
  (2 ficheiros, +246; `Cargo.toml`/`Cargo.lock` intactos no commit).

## RED / GREEN
- RED: `cargo test -p talune-app video_quality` com só testes → 23 erros E0425/E0433.
- GREEN: 7 testes passam após implementar (keeps_when_fast, steps_down_when_slow,
  gives_up_at_lowest, no_flap_on_spike, start_tier_software_is_lowest,
  tier_file_roundtrip_and_corrupt_is_none, fps_zero_does_not_panic).
- Suite completa `-p talune-app`: 171 passed + 2 (windows_icon), 0 failed (base: 164 + 7 novos).
- `cargo fmt --check`: os meus 2 ficheiros limpos.
- `cargo clippy --all-targets`: sem avisos novos meus (1 collapsible-if meu corrigido
  com let-chains); restam `dead_code` do módulo (sem consumidor até às próximas tasks)
  e 2 avisos pré-existentes em `video_cover.rs`.

## Self-review
- `GiveUp` não muda o nível; `pixels()` sempre válido (`new`/`start_tier` limitam à escada).
- `load_tier`: só idade > 7d rejeita; mtime futuro/ilegível aceita conteúdo.
- `save_tier` melhor-esforço sem erro, como pedido.
- `observe(Duration::ZERO)` como 1ª amostra: sem pânico, sem efeito na sequência.

## Concerns
1. `nix develop` inutilizável no sandbox (fetcher lock read-only); usei `cargo` direto
   (toolchain 1.98.0 = a pinned em `rust-toolchain.toml`).
2. O workspace quebra em worktrees: `Cargo.toml` usa `../Velora Audio/...`, que não
   resolve sob `.muse/worktrees/`. Testei com `sed` para caminho absoluto e **reverti
   antes do commit**. Sem symlink ou layout esperado, `cargo` nem carrega o manifesto.
3. `cargo fmt --check` no pacote acusa `video_cover.rs:506` (base, intocado; reverti o
   churn do rustfmt). Gate de fmt do pacote todo já falha antes de mim.
4. `dead_code` no binário até às tasks consumidoras — esperado, não regressão.
