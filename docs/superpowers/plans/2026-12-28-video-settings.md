# Fullscreen cover governor + settings cleanup Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Adaptive fullscreen animated-cover quality without a setting, clearer settings, Last.fm login without user-supplied keys.

**Architecture:** Pure `video_quality` module (governor + persisted tier) wired into `CoverPlayer`/shell reload; settings changes are UI/i18n only; Last.fm swaps user keys for build-time embedded keys.

**Tech Stack:** Rust, gpui (vendored gpui-pre), talune-lastfm. Run tests with `nix develop -c cargo test -p talune-app` (needs the nix dev shell).

**Spec:** docs/superpowers/specs/2026-12-28-video-settings-design.md

## Global Constraints
- User-facing text in pt-BR, en and es (`crates/app/src/i18n.rs`, three catalogs; every new/changed field in all three).
- User-facing term is "capa animada", never "clipe".
- Code comments in Portuguese like the surrounding code. No new crates.
- Do only your task's files; never touch `vendor/`. Task 8 alone may add an optional runtime-loaded dependency (see its text).
- Commit format: `feat|fix(area): resumo` in Portuguese. Commit when green.

## Review Focus
- Governor with fps outside 1..240 or 0-length windows must not divide by zero or flap.
- Persisted tier file missing/corrupt must fall back to the max tier without error.
- "Sem limite" toggled off must restore the previously selected limit.
- Last.fm with no embedded key must not show an empty/broken section nor panic.

---

### Task 1: Quality governor (pure logic)

**Files:**
- Create: `crates/app/src/video_quality.rs`
- Modify: `crates/app/src/main.rs` (add `mod video_quality;`)

**Interfaces:**
- Produces: `pub const LADDER: [u32; 4] = [1280, 750, 640, 320];`
  `pub enum Decision { Keep, StepDown, GiveUp }`
  `pub struct Governor` with `Governor::new(start_tier: usize, fps: f64) -> Self`, `fn observe(&mut self, decode: std::time::Duration) -> Decision`, `fn tier(&self) -> usize`, `fn pixels(&self) -> u32`, `fn show_all_frames(&self) -> bool` (true when EMA decode <= 0.7*budget).
  `pub fn start_tier(software_adapter: bool, saved: Option<usize>) -> usize` (software → last index; else saved or 0).
  `pub fn load_tier(dir: &std::path::Path) -> Option<usize>` / `pub fn save_tier(dir: &std::path::Path, tier: usize)` — file `video_tier` in `dir`; load returns None for missing/corrupt/out-of-range content; entries older than 7 days (mtime) are ignored.
- Rule: EMA (alpha 0.2) of decode ms vs budget = 1000/fps (fps clamped by `crate::video_cover::effective_fps`). StepDown after 30 consecutive observations with EMA > 1.0*budget; GiveUp instead of StepDown at the last tier. Observations reset the streak when EMA drops below budget.

- [ ] **Step 1: Write failing tests** in `video_quality.rs` `#[cfg(test)]`: `keeps_when_fast` (3 ms @30fps ×100 → all Keep, `show_all_frames()` true), `steps_down_when_slow` (80 ms ×30 → last is StepDown, tier 1), `gives_up_at_lowest` (start tier 3, 80 ms ×30 → GiveUp), `no_flap_on_spike` (one 80 ms among 3 ms → Keep), `start_tier_software_is_lowest`, `tier_file_roundtrip_and_corrupt_is_none` (tempdir via `std::env::temp_dir()` unique name), `fps_zero_does_not_panic`.
- [ ] **Step 2: Run** `nix develop -c cargo test -p talune-app video_quality` — expect FAIL (module missing).
- [ ] **Step 3: Implement** the module per Interfaces.
- [ ] **Step 4: Run** the same command — expect all PASS.
- [ ] **Step 5: Commit** `feat(video): governor de qualidade da capa animada`.

### Task 2: Wire governor into the fullscreen cover

**Files:**
- Modify: `crates/app/src/video_cover.rs`, `crates/app/src/shell/mod.rs` (only `refresh_cover_loop`, `spawn_cover_timer`, `cover_surface`/URL size selection, and the new tier state)

**Interfaces:**
- Consumes: everything produced by Task 1.
- Produces: `CoverPlayer` reports per-frame decode time to a `Governor` (measured around `proximo_quadro` in the background thread; expose `CoverPlayer::take_decision(&mut self) -> Option<Decision>`); `Shell` field `cover_tier: usize` used by `surface_pixels`/URL for `CoverSurface::NowPlaying` (Detail/Player unchanged); on `StepDown` the shell bumps `cover_tier`, `save_tier`s it to the app cache dir, and reloads via `refresh_cover_loop`; on `GiveUp` it disables the loop for NowPlaying (static cover) for the session.
- `Shell` start tier: `start_tier(software_adapter, load_tier(dir))` where software adapter = best-effort from the wgpu adapter type if reachable from the shell without touching `vendor/`; otherwise `false` (document in the report how you decided).

- [ ] **Step 1: Failing tests** in `video_cover.rs`: `player_reports_stepdown_when_decode_is_slow` (fake source sleeping 80 ms/frame at 30 fps, call `tick()` repeatedly until a `Decision::StepDown` is returned by `take_decision`, bounded by 5 s), `player_keeps_when_fast`.
- [ ] **Step 2: Run** `nix develop -c cargo test -p talune-app video_cover` — expect FAIL.
- [ ] **Step 3: Implement**; also remove the `cover perf` debug (keep one throttled `target: "talune_app::perf"` line every 120 frames) and the stale TESTE comments.
- [ ] **Step 4: Run** `nix develop -c cargo test -p talune-app` — all PASS. 
- [ ] **Step 5: Commit** `feat(video): capa animada fullscreen adapta a qualidade ao que a máquina aguenta`.

### Task 3: Cover disk cache settings — wording and unlimited behavior

**Files:**
- Modify: `crates/app/src/i18n.rs`, `crates/app/src/shell/mod.rs` (the "cover-cache" settings block and `settings_segmented`)

**Interfaces:**
- Produces: `fn settings_segmented_disabled(...)`-style support (or a `disabled: bool` parameter) so the 4 buttons render dimmed with no selected highlight and ignore clicks when `settings.cover_cache_unlimited` is true.

- [ ] **Step 1: Failing test**: pure helper `fn limite_ativo(unlimited: bool, idx: usize) -> Option<usize>` in `cover_cache.rs` returning `None` when unlimited; test `limite_ativo_none_quando_sem_limite` and `limite_ativo_some_quando_limitado`.
- [ ] **Step 2: Run** `nix develop -c cargo test -p talune-app cover_cache` — FAIL.
- [ ] **Step 3: Implement** helper, apply spec S1, S2, S3 texts in pt/en/es, wire the disabled look in the shell block.
- [ ] **Step 4: Run** `nix develop -c cargo test -p talune-app` — PASS.
- [ ] **Step 5: Commit** `fix(settings): capas animadas no disco — textos claros e limite desativado com Sem limite`.

### Task 4: Hide system accent on Linux

**Files:**
- Modify: `crates/app/src/shell/mod.rs` (accent row), `crates/app/src/main.rs` (`theme::init(..., accent_system)`), `crates/app/src/settings.rs` if needed

**Interfaces:**
- Produces: `pub fn accent_system_supported() -> bool` in `crates/app/src/settings.rs` (`!cfg!(target_os = "linux")`), used by the row and by `main.rs` (`app_settings.accent_system && accent_system_supported()`).

- [ ] **Step 1: Failing test** `accent_system_supported_matches_platform` in `settings.rs` tests (`assert_eq!(accent_system_supported(), !cfg!(target_os = "linux"))`).
- [ ] **Step 2–4:** run, implement (row not rendered when unsupported), run `nix develop -c cargo test -p talune-app`.
- [ ] **Step 5: Commit** `fix(settings): esconde cor de destaque do sistema no Linux`.

### Task 5: GPU row shows the adapter, not env vars

**Files:**
- Modify: `crates/app/src/main.rs` (`gpu_label`), `crates/app/src/gpu.rs`, `crates/app/src/shell/mod.rs` only if the label plumbing needs it

**Interfaces:**
- Produces: `pub fn gpu_display_label(adapter_name: Option<&str>) -> String` in `gpu.rs`: `Some(n)` → trimmed name (strip trailing "(Vulkan)"/backend parentheses), `None`/empty → `"Padrão do sistema"`. Never contains "DRI_PRIME".

- [ ] **Step 1: Failing tests** `gpu_label_usa_o_nome_do_adaptador`, `gpu_label_sem_nome_e_padrao`, `gpu_label_nunca_cita_variavel_de_ambiente`.
- [ ] **Step 2–4:** run, implement; obtain the adapter name from the existing wgpu context log source if reachable without editing `vendor/`; otherwise use the `None` label and say so in the report. Ledger note: DRI_PRIME=1 applied but Intel adapter selected — investigate cause read-only and write the finding in the report.
- [ ] **Step 5: Commit** `fix(settings): GPU mostra o adaptador, sem variáveis de ambiente`.

### Task 6: Last.fm with embedded app key, browser login

**Files:**
- Modify: `crates/app/src/lastfm_auth.rs`, `crates/app/src/shell/mod.rs` (Last.fm settings block + login handlers), `crates/app/src/i18n.rs`

**Interfaces:**
- Produces: `pub fn embedded_credentials() -> Option<(&'static str, &'static str)>` in `lastfm_auth.rs` (`option_env!` of `TALUNE_LASTFM_API_KEY` / `TALUNE_LASTFM_API_SECRET`, `None` when absent or empty); `pub fn embedded_client() -> Option<LastFmClient>`; `pub fn credentials_from(key: Option<&'static str>, secret: Option<&'static str>) -> Option<(&'static str, &'static str)>` (pure, testable).
- UI: section hidden when `embedded_credentials()` is `None`; otherwise Scrobble switch + Conectar/“Conectado como X”/Desconectar. Remove the key/secret rows and their i18n fields (`lastfm_key*`, `lastfm_secret*`, `lastfm_paste`, `lastfm_clear`, `lastfm_need_key`) in all three catalogs; add `lastfm_connected_as` ("Conectado como {user}" style, plain string + user concatenated).

- [ ] **Step 1: Failing tests** `credentials_from_none_se_faltar_ou_vazio` (None/Some("")/Some("k"),None → None; both set → Some), keep existing lastfm tests compiling.
- [ ] **Step 2–4:** run `nix develop -c cargo test -p talune-app lastfm`, implement, then the full `nix develop -c cargo test -p talune-app`.
- [ ] **Step 5: Commit** `feat(lastfm): login pelo navegador com a chave do app, sem colar chave/segredo`.

### Task 7: "GPU dedicada" toggle that actually selects the discrete GPU

**Files:**
- Modify: `crates/app/src/gpu.rs`, `crates/app/src/main.rs` (the `apply_discrete_gpu_env` call site)

**Interfaces:**
- Produces: `pub struct PciGpu { pub vendor: u32, pub device: u32, pub boot_vga: bool }`; `pub fn discrete_device_id(gpus: &[PciGpu]) -> Option<u32>` (pure: the device id of the non-boot-VGA GPU whose vendor is 0x10de or 0x1002 and only when another GPU exists; `None` otherwise); `pub fn read_sysfs_gpus(root: &std::path::Path) -> Vec<PciGpu>` (reads `<root>/card*/device/{vendor,device,boot_vga}`, tolerant of missing files); `pub fn zed_device_env(prefer_discrete: bool, current: Option<&str>, gpus: &[PciGpu]) -> Option<(&'static str, String)>` returning `("ZED_DEVICE_ID", "<hex like 0x2820>")` only when prefer_discrete, the user has not set `ZED_DEVICE_ID`, and a discrete GPU exists.
- Behavior: Linux only, applied before window init next to the existing `DRI_PRIME` logic (keep `DRI_PRIME` for Mesa). Cause (verified in `vendor/gpui-fast-wgpu/src/wgpu_context.rs::sort_adapters`): compositor-GPU match outranks Discrete>Integrated; `ZED_DEVICE_ID` is tier 0. The existing retry-without-env path on window open failure must also unset `ZED_DEVICE_ID`.

- [ ] **Step 1: Failing tests** in `gpu.rs`: `discrete_escolhida_no_hibrido` (Intel boot_vga + NVIDIA 0x2820 → Some(0x2820)), `sem_discreta_nao_define` (single Intel → None), `usuario_manda` (current Some("0x1") → None), `preferencia_desligada_nao_define`, `sysfs_tolera_arquivos_ausentes` (temp dir with a card missing `device`).
- [ ] **Step 2: Run** `nix develop -c cargo test -p talune-app gpu` — FAIL.
- [ ] **Step 3: Implement**; log one line `target: "talune_app::perf"` with the chosen id.
- [ ] **Step 4: Run** `nix develop -c cargo test -p talune-app` — PASS.
- [ ] **Step 5: Commit** `fix(gpu): preferência pela GPU dedicada escolhe a discreta de verdade`.

### Task 8: Hardware H.264 decode (VA-API) for the animated cover, OpenH264 as fallback

**Files:**
- Create: `crates/engine/src/h264_vaapi.rs` (and a short `docs/superpowers/specs/2026-12-28-vaapi-decision.md`)
- Modify: `crates/engine/src/h264.rs`, `crates/engine/src/lib.rs`, `crates/app/src/video_cover.rs` (decoder construction only), `flake.nix` only if a runtime library path is needed

**Interfaces:**
- Consumes: existing `talune_engine::h264::{Decoder, Frame}` (`Decoder::load() -> Option<Decoder>`, `decode(&mut self, au: &[u8]) -> Result<Option<Frame>, _>`, `Frame { width, height, rgb }`).
- Produces: `pub enum AnyDecoder { Hardware(VaapiDecoder), Software(Decoder) }` with `decode(&mut self, au: &[u8]) -> Result<Option<Frame>, DecodeError>` and `pub fn is_hardware(&self) -> bool`; `pub fn AnyDecoder::load_best() -> Option<AnyDecoder>` trying VA-API first, then OpenH264; `pub fn nv12_to_bgr(y: &[u8], uv: &[u8], width: usize, height: usize, stride: usize) -> Vec<u8>` (pure, tested).
- Constraint exception to Global Constraints: a new crate dependency is allowed here ONLY if it is optional/runtime-loaded (dlopen of `libva.so.2`/`libva-drm.so.2`, the same pattern the engine already uses for OpenH264) and the build still succeeds on machines without libva. No hard link-time dependency on libva.

- [ ] **Step 1: Spike and decision (write `2026-12-28-vaapi-decision.md`)**: compare (a) hand-written libva FFI with H.264 SPS/PPS/slice parsing, (b) `cros-codecs`/`cros-libva` crates, (c) `libavcodec` with `hwaccel=vaapi` loaded at runtime. Pick the smallest option that satisfies the no-link-time-dependency constraint; state exactly which parts cannot be verified without a GPU.
- [ ] **Step 2: Failing tests**: `nv12_to_bgr_converte_cores_conhecidas` (2x2 NV12 black/white/red patches vs expected BGR bytes), `nv12_to_bgr_respeita_stride`, `load_best_cai_para_software_sem_libva` (with libva absent the result is `Software` or `None`, never a panic), `any_decoder_software_decodifica_o_mesmo_fixture_de_antes` (reuse the existing OpenH264 test fixture if one exists).
- [ ] **Step 3: Implement** per the decision; `video_cover.rs` builds its decoder through `AnyDecoder::load_best()` and logs once (`target: "talune_app::perf"`) whether hardware or software is used; the quality governor from Task 2 must receive decode times from either decoder, and when `is_hardware()` the start tier is the top of the ladder.
- [ ] **Step 4: Run** `nix develop -c cargo test -p talune-engine -p talune-app` — PASS; also `nix develop -c cargo build -p talune-app` on a machine path without libva.
- [ ] **Step 5: Commit** `feat(video): decode H.264 por VA-API com OpenH264 de fallback`.
