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

> Tasks 9-13 were added after the user tested the branch. Task 8 delivered only groundwork (probe, `nv12_to_bgr`, `AnyDecoder` facade); Task 9 is the real hardware decode.

### Task 9: Real VA-API H.264 decode behind `AnyDecoder`

**Files:**
- Modify: `crates/engine/src/h264_vaapi.rs` (may split into `h264_vaapi/{mod,bitstream,dpb}.rs` if it grows past ~900 lines), `crates/engine/src/h264.rs` only for the facade, `crates/app/src/video_cover.rs` only for the activation gate
- Test fixtures (already committed): `crates/engine/tests/fixtures/h264/{main-bf2-640,baseline-640,high-bf3-640}.h264` — Annex B streams from ffmpeg/libx264, 640x640, 4:2:0 8-bit. The real TIDAL clips are **Main profile level 4.0, 1280x1280, B-frames (2 reorder), 30 fps**, so B-frame reordering by POC is mandatory.

**Interfaces:**
- Consumes: existing `VaapiDecoder::load()` probe, `nv12_to_bgr`, `AnyDecoder { Hardware, Software }`, `Frame { width, height, rgb }` (note `rgb` holds B,G,R order — keep whatever `nv12_to_bgr` and the OpenH264 path already agree on).
- Produces: `VaapiDecoder::decode(&mut self, au: &[u8]) -> Result<Option<Frame>, H264Error>` that really decodes: parse SPS/PPS/slice headers from the Annex B access unit (new pure module with unit tests: Exp-Golomb reader, emulation-prevention removal, SPS fields incl. frame cropping and `pic_order_cnt_type` 0/1/2, PPS, slice header up to what VA needs), fill `VAPictureParameterBufferH264`, `VAIQMatrixBufferH264` (flat/default when no scaling lists), `VASliceParameterBufferH264` + slice data buffers, manage the DPB and output order by POC (bumping with `max_num_reorder_frames`/`num_ref_frames`), read the surface back as NV12 (`vaDeriveImage` or `vaGetImage`) and convert with `nv12_to_bgr`. Output must respect frame cropping.
- Device: iterate `/dev/dri/renderD*` (or the node in env `TALUNE_VAAPI_DEVICE`), `vaGetDisplayDRM`, pick the first node that initializes AND reports `VAProfileH264Main|High|ConstrainedBaseline` with `VAEntrypointVLD` via `vaQueryConfigEntrypoints`. Honor `LIBVA_DRIVER_NAME` if the user set it; never set it.
- Safety rules: any unsupported feature (interlaced/field pics, FMO/ASO, 4:2:2/4:4:4, bit depth != 8, MBAFF, SVC/MVC, more than 16 refs, parse error, VA error, device lost) makes `decode` return `Err(H264Error::Unsupported)` ONCE and the caller (`AnyDecoder`) permanently falls back to OpenH264 for that stream by re-feeding from the next IDR — never a panic, never a hang, never a frozen picture. All libva calls via `dlopen` (`libloading`), no link-time dependency, build must pass without libva.
- Activation: hardware is tried first by `AnyDecoder::load_best()` ONLY after the equivalence test below passes on the orchestrator's machine; kill switch `TALUNE_VAAPI=0` forces software. Remove the `TALUNE_VAAPI=1` opt-in gate at that point. The quality governor must treat hardware as top tier (already wired via `is_hardware()`); additionally when `is_hardware()` the fullscreen requests 1280.

- [ ] **Step 1: Failing pure tests** (no GPU): `bitreader_exp_golomb_valores_conhecidos`, `remove_emulation_prevention`, `sps_main_640_campos` (parse the SPS NAL of `main-bf2-640.h264`: 640x640, profile 77, `max_num_reorder`/`num_ref_frames` plausible, POC type), `sps_cropping_aplicado` (use the crop of the 640x640 stream or a hand-built SPS), `poc_ordena_saida_com_b_frames` (feed the slice headers of `main-bf2-640.h264` through the POC/DPB logic only — no GPU — and assert output order is strictly increasing POC and frame count equals the stream's), `desconhecido_vira_unsupported` (interlaced / 4:2:2 hand-built SPS).
- [ ] **Step 2: Failing GPU equivalence test** `vaapi_equivale_ao_software` (`#[ignore]`-free but self-skipping when no VA device/libva/driver is found, printing "SKIP"): decode each of the three fixtures with OpenH264 and with VA-API; assert same frame count, same dimensions, and per frame mean absolute difference of the BGR bytes < 4.0 (the two decoders agree bit-exactly on conformant streams modulo color path; allow tolerance). The orchestrator runs this outside the sandbox where `/dev/dri` exists; the sandboxed agent will see SKIP — that is expected, it must still make the pure tests pass.
- [ ] **Step 3: Implement**; keep unsafe blocks small with `// SAFETY:` comments in Portuguese; free every VA object (config, context, surfaces, buffers) in `Drop`/after use.
- [ ] **Step 4: Run** `nix develop -c cargo test -p talune-engine` — PASS (GPU test SKIPs in the sandbox).
- [ ] **Step 5: Commit** `feat(video): decode H.264 por VA-API de verdade (B-frames, POC, fallback)`.

### Task 10: Clickable artist on rails

**Files:**
- Modify: `crates/app/src/fake.rs` (`Card`), `crates/app/src/shell/mod.rs` (rail/card rendering and artist navigation)

**Interfaces:**
- Produces: `pub struct CardArtist { pub id: u64, pub name: String }` and `Card.artists: Vec<CardArtist>` (empty by default; update every `Card { .. }` construction, using `..Default` or explicit `artists: Vec::new()`); populate it wherever a `Card` is built from `talune_model` albums/tracks/mixes that carry artists. `pub fn artist_segments(subtitle: &str, artists: &[CardArtist]) -> Vec<Segment>` (pure, in `fake.rs` or `ui.rs`) splitting a subtitle like "A, B & C" into `Segment::Artist(CardArtist)` / `Segment::Text(String)` pieces so each known artist name becomes a link and the rest stays text.
- UI: in every rail card (home, search, mixes, library rails) the subtitle renders each matched artist name as a clickable, hover-underlined span that opens that artist's page (reuse the existing open-artist navigation used elsewhere, e.g. from the track list at `shell/mod.rs` ~3440 / the `--artist` seed); clicking elsewhere on the card keeps its current behavior; a click on the artist must NOT also trigger the card click (stop propagation).

- [ ] **Step 1: Failing tests** for `artist_segments`: `um_artista`, `varios_artistas_virgula_e_e_comercial`, `nome_desconhecido_fica_texto`, `sem_artistas_devolve_texto_puro`, `nomes_repetidos_nao_quebram`.
- [ ] **Step 2: Run** `nix develop -c cargo test -p talune-app artist_segments` — FAIL.
- [ ] **Step 3: Implement** data plumbing + rendering + click. 
- [ ] **Step 4: Run** `nix develop -c cargo test -p talune-app` — PASS.
- [ ] **Step 5: Commit** `fix(home): artista clicável nos trilhos`.

### Task 11: Home "Continuar" button must play

**Files:**
- Modify: `crates/app/src/shell/mod.rs` (the `hero-continuar` button in the "Continuar ouvindo" hero, ~line 6309)

**Interfaces:**
- Produces: `pub fn continue_target(card_id: &str, queue_context: Option<&str>, current_track: Option<u64>, card_tracks: &[u64]) -> Option<u64>` (pure): returns the track to start — the current track when the card's collection is the one already loaded in the queue and a current track exists; otherwise the first track of the card; `None` when the card has no tracks.
- UI: the `hero-continuar` button gets an `on_click`/id-wrapper like `hero-detalhe` has and starts playback of the card's collection from `continue_target` using the same play path the detail view's play button uses (find it; do not duplicate engine logic). When tracks are not loaded yet, fetch them first (same loader the detail view uses) and then play. Visible feedback is the player bar updating; do not add new copy.

- [ ] **Step 1: Failing tests** `continue_target_usa_a_faixa_atual_da_mesma_colecao`, `continue_target_primeira_faixa_de_outra_colecao`, `continue_target_sem_faixas_e_none`.
- [ ] **Step 2–4:** run, implement, run the full `nix develop -c cargo test -p talune-app`.
- [ ] **Step 5: Commit** `fix(home): botão Continuar toca a faixa`.

### Task 12: Volume popover stays open when moving from icon to slider

**Files:**
- Modify: `crates/app/src/shell/mod.rs` (the `bar-volume-wrap` / `volume-popup` block, ~line 16140-16300)

**Interfaces:**
- Cause (verified): the popup container is `absolute().bottom(px(64.0))` over a 56px-tall icon wrapper, leaving an 8px dead gap between icon and popup; crossing it fires `on_hover(false)` on the icon before the popup reports hover, so `volume_popup_open` goes false and the popup closes before the pointer arrives.
- Produces: `pub fn volume_popup_should_stay_open(icon_hovered: bool, popup_hovered: bool, dragging: bool) -> bool` (pure) used by both hover handlers; and a geometry fix: the hover region of the popup includes a transparent bridge covering the gap (e.g. position the popup's container with `bottom(px(56.0))` and put an 8px transparent padding strip inside the hover-tracked element), so there is no pointer position between icon and popup where both are un-hovered. Dragging the slider and leaving the popup bounds must keep it open until mouse-up (existing `volume_dragging`). The horizontal pill volume stays unchanged.

- [ ] **Step 1: Failing test** `volume_popup_should_stay_open_tabela` (all 8 boolean combinations).
- [ ] **Step 2–4:** run, implement, run the full suite.
- [ ] **Step 5: Commit** `fix(player): popover de volume não fecha ao subir o mouse`.

### Task 13: Cover cache limit as a slider (replaces buttons + "Sem limite" switch)

**Files:**
- Modify: `crates/app/src/shell/mod.rs` (cover-cache settings block), `crates/app/src/i18n.rs`, `crates/app/src/cover_cache.rs`, `crates/app/src/settings.rs` only if the persisted fields need a tweak

**Interfaces:**
- Produces in `cover_cache.rs`: `pub const LIMITES_GB: [f64; 4] = [0.25, 0.5, 1.0, 2.0];` (reuse the existing values/constants if already there), `pub fn passo_do_slider(max_gb: f64, unlimited: bool) -> usize` (0..=4, 4 = Sem limite) and `pub fn aplicar_passo(passo: usize) -> (f64, bool)` returning `(max_gb, unlimited)` — moving to step 4 sets `unlimited = true` and leaves `max_gb` at the last finite value passed in by the caller (provide `aplicar_passo(passo, ultimo_gb: f64) -> (f64, bool)`), moving back to 0..=3 sets `unlimited = false` and the matching size. Remove `limite_ativo`/disabled-button logic from Task 3 if it becomes dead.
- UI: one row "Limite" (same row title/sub-text as now, sub-text updated so it also explains that the last stop means no limit: pt "Espaço máximo no disco. Ao passar dele, as capas animadas mais antigas são apagadas. No último ponto, sem limite.", en/es equivalents) with a horizontal 5-stop slider (stops labeled 256 MB, 512 MB, 1 GB, 2 GB, "Sem limite"/"No limit"/"Sin límite" under or beside the track, current stop highlighted, current value text on the right). Drag and click on the track both set the stop; keyboard left/right if the kit supports focus. The separate "Sem limite" switch row is removed. Persist on change like the other settings; enforce the budget exactly as before.
- Reuse an existing slider/bar interaction from the file (volume bar or progress bar) rather than inventing a new widget; if none is reusable, add a small private helper `settings_slider_stops(...)` next to `settings_segmented`.

- [ ] **Step 1: Failing tests** `passo_do_slider_mapeia_os_cinco_pontos`, `aplicar_passo_ultimo_e_sem_limite_e_preserva_gb`, `aplicar_passo_voltar_restaura_limite`, `ida_e_volta_nao_perde_o_limite`, plus catalog test that the new "no limit" label exists in pt/en/es.
- [ ] **Step 2–4:** run, implement, run the full suite.
- [ ] **Step 5: Commit** `feat(settings): limite do cache das capas em slider com ponto "Sem limite"`.
