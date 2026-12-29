# Task 3 — Cover disk cache settings (report)

DESTINO: copiar este conteúdo para
`/home/gusmunix/Developer/Talune-GPUI/.superpowers/sdd/2026-12-28-video-settings/reports/task-3-report.md`
(subagente sem escrita fora do worktree: filesystem somente-leitura).

Commit: `03dd924` — `fix(settings): capas animadas no disco — textos claros e limite desativado com Sem limite`.
Branch: `work/l2-settings`, worktree `run-l2-settings`. Only 3 files touched
(all listed in the brief): `crates/app/src/cover_cache.rs`,
`crates/app/src/i18n.rs`, `crates/app/src/shell/mod.rs`.

## O que mudou

- `cover_cache.rs`: novo helper puro `pub fn limite_ativo(unlimited: bool,
  idx: usize) -> Option<usize>` — `None` com "Sem limite" ligado, senão
  `Some(idx)`. Desligar restaura a seleção anterior porque o toggle nunca
  altera `settings.cover_cache_max_gb` (comportamento já existente,
  preservado). Testes `limite_ativo_none_quando_sem_limite` e
  `limite_ativo_some_quando_limitado`.
- `i18n.rs` (S1 + S3, nos três catálogos, sem "clipe"):
  - pt: título `Capas animadas no disco`; sub `As capas animadas ficam no
    disco para não baixar de novo.`; limite-sub `Espaço máximo no disco.
    Ao passar dele, as capas animadas mais antigas são apagadas.`
    (verbatim da spec); limpar-sub `Apaga as capas animadas guardadas
    no disco.`
  - en: `Animated covers on disk`; `Animated covers stay on disk so they
    are not downloaded again.`; `Maximum disk space. When over it, the
    oldest animated covers are deleted.`; `Deletes the animated covers
    stored on disk.`
  - es: `Portadas animadas en disco`; `Las portadas animadas se guardan
    en disco para no descargarlas de nuevo.`; `Espacio máximo en disco.
    Al superarlo, las portadas animadas más antiguas se eliminan.`;
    `Borra las portadas animadas guardadas en disco.`
- `shell/mod.rs` (S2): novo `fn settings_segmented_disabled(prefixo,
  opcoes)` — mesma fileira sem destaque de seleção, `opacity(0.4)`, sem
  `cursor_pointer`/hover/`on_click` (cliques ignorados). O bloco
  cover-cache usa `limite_ativo(unlimited, indice_do_limite(max_gb))`:
  `Some(idx)` → `settings_segmented` normal, `None` → variante apagada
  (via `into_any_element()` para unificar os tipos). Demais chamadas de
  `settings_segmented` intactas.

## RED → GREEN

- RED: `cargo test -p talune-app cover_cache` falhou com
  `error[E0425]: cannot find function limite_ativo in this scope` (3x).
- GREEN focado: `cargo test -p talune-app cover_cache` → 16 passed,
  0 failed (inclui os 2 testes novos).
- Suite completa: `cargo test -p talune-app` → 166 passed + 2 passed
  (integration), 0 failed.
- `cargo fmt --check -p talune-app`: meus 3 arquivos limpos (1 hunk meu
  corrigido manualmente para a forma do rustfmt). Resta 1 diff
  pré-existente em `crates/app/src/video_cover.rs:506` — arquivo da Task 2,
  não tocado.
- `cargo clippy -p talune-app --all-targets`: 3 warnings, todos em
  `video_cover.rs:346,507,508` (Task 2, pré-existentes, não meus).

## Self-review

- `acao_limite_capas` (Arc) movido só no braço `Some`; braço `None` não
  usa — compila sem clone extra.
- Nenhum outro "clipe"/"clip" restante nos campos `cover_cache_*`
  (verificado por grep nos três catálogos).
- Persistência (`settings.rs`) inalterada: `cover_cache_max_gb` e
  `cover_cache_unlimited` já faziam roundtrip (teste existente
  `cover_cache_roundtrip_preserves_values` passa).

## Concerns

- En/es de S1/S3 são equivalentes redigidos por mim (a spec dá o pt
  verbatim e pede "en/es equivalents"); vale revisão de falante.
- `video_cover.rs` tem 1 diff de `fmt` + 3 warnings de clippy
  pré-existentes — ficam para a Task 2.
