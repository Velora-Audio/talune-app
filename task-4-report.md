# Task 4 — Hide system accent on Linux — report

Status: DONE. Commit `62f1da3` (`fix(settings): esconde cor de destaque do sistema no Linux`).

## What changed (3 files, +41/−20)

- `crates/app/src/settings.rs`: new `pub fn accent_system_supported() -> bool`
  (`!cfg!(target_os = "linux")`), plus test
  `accent_system_supported_matches_platform` asserting the function equals
  `!cfg!(target_os = "linux")` verbatim per brief.
- `crates/app/src/shell/mod.rs`: the "Cor de destaque do sistema" settings row
  is now wrapped in `.when(crate::settings::accent_system_supported(), …)`,
  so it is not rendered on Linux; toggle logic unchanged elsewhere.
- `crates/app/src/main.rs`: `theme::init` now receives
  `app_settings.accent_system && settings::accent_system_supported()`, so a
  stale `accent_system = true` in `settings.json` cannot enable the OS accent
  on Linux.

## TDD

- RED: `cargo test -p talune-app settings` failed to compile with
  `E0432: unresolved import super::accent_system_supported` (function did
  not exist yet). Note: `nix develop -c …` is unusable in this sandbox
  (read-only `/home/gusmunix/.cache/nix` fetcher lock), so plain `cargo`
  was used; also the package has no lib target, so `cargo test -p talune-app`
  (bin `talune` test) is the correct invocation, not `--lib`.
- GREEN: after implementing, `accent_system_supported_matches_platform … ok`;
  14/14 in the `settings` filter pass.

## Full suite / lint

- `cargo test -p talune-app`: 167 passed, 0 failed (+ 2 passed in
  `windows_icon`); no failures.
- `cargo fmt -p talune-app -- --check`: my 3 files clean. One diff remains in
  `crates/app/src/video_cover.rs:506`, which I did not touch (pre-existing
  in the worktree/base); left alone to avoid out-of-scope edits.
- `cargo clippy -p talune-app --all-targets`: finished with no errors and no
  new warnings.

## Self-review findings / concerns

- `.when` on the `v_flex()` chain compiles (GPUI flex Div supports it) and
  the full bin test target builds, confirming the gating type-checks.
- No persistence/migration change: a Linux user with `accent_system: true`
  keeps the stored value but it is ignored at startup and the row is hidden,
  so they cannot re-enable it. If the spec wanted the stored value reset,
  that would be a follow-up, not done here.
- Concern (minor): `video_cover.rs` fmt drift is pre-existing; the
  orchestrator's suite may flag the formatter gate on that file, unrelated
  to this task.
