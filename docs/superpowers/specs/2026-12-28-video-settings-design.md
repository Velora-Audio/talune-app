# Fullscreen animated cover + settings cleanup — design

## Intent
The fullscreen now-playing animated cover (H.264 loop from TIDAL) must play at the highest quality the machine sustains, with no extra setting. Settings must stop leaking implementation details and confusing wording.

## Facts (measured)
- Decode is software OpenH264 on CPU in every case; the GPU does not speed it up. Measured: 320² = 3 ms/frame, 1280² = 61-102 ms/frame; the 30 fps budget is 33 ms.
- So "GPU → max, CPU → lower" is implemented as *measured throughput*: start at the max, measure decode time per frame, step down when it cannot keep up. A software renderer (llvmpipe/CPU adapter) starts low.

## Requirements
- V1 Quality governor (no UI, no setting): ladder of served sizes `[1280, 750, 640, 320]` (use `talune_model::VIDEO_COVER_SIZES` values that exist). Start at 1280, or 320 when the wgpu adapter is a software/CPU one (if not readable, no prior). Rule per decoded frame window (EMA of decode ms vs frame budget = 1000/fps):
  - decode <= 0.7*budget: show every frame (Keep).
  - 0.7*budget < decode <= 1.0*budget: Keep size, drop frames to follow the clock (already how `show_elapsed` works).
  - decode > 1.0*budget for N consecutive windows: StepDown one tier (reload the stream at the lower size).
  - already at lowest tier and still > 1.0*budget: give up animation, static cover.
- V2 The learned tier is remembered per machine (a small file in the app cache dir, not in `Settings`, no UI), so the next run starts there. Never steps back up automatically within a run; an app restart retries one tier up after 7 days (keep simple: store timestamp).
- V3 Remove the debug instrumentation (`cover perf` at every frame < 40); keep a throttled perf line (every 120 frames).
- S1 Cover disk cache texts (pt/en/es): "Limite" sub-text must say plainly: "Espaço máximo no disco. Ao passar dele, as capas animadas mais antigas são apagadas." (en/es equivalents).
- S2 When "Sem limite" is on, the 256 MB/512 MB/1 GB/2 GB buttons are disabled: dimmed, no selected highlight, clicks ignored. Turning it off restores the previous selection.
- S3 Terminology: the user-facing term is "capa animada"/"capas animadas" (never "clipe"). Section title "Armazenamento em disco das capas" → "Capas animadas no disco"; subtitle "As capas animadas ficam no disco para não baixar de novo."; clear row sub "Apaga as capas animadas guardadas no disco." (en: "animated covers", es: "portadas animadas").
- S4 "Cor de destaque do sistema" row is not shown on Linux (`cfg!(target_os = "linux")`), and `accent_system` is forced off there.
- S5 GPU row in "Sobre": shows the adapter name in use (e.g. "Intel Iris Xe Graphics") or "Padrão do sistema" when unknown. Never shows env var names (`DRI_PRIME`). Row title "GPU" keeps. Note for the ledger: the log shows DRI_PRIME=1 applied yet an Intel adapter selected; report it, do not fix unless trivial.
- L1 Last.fm: the user never pastes an API key/secret. The app embeds its own registered key/secret at build time (`option_env!("TALUNE_LASTFM_API_KEY")`, `option_env!("TALUNE_LASTFM_API_SECRET")`). Settings show: Scrobble switch; "Conectar" (opens the browser auth page, existing `begin_login`/`wait_session` flow) → "Conectado como <user>" + "Desconectar". If the build has no embedded key, the whole Last.fm section is hidden. Old `lastfm_key` setting and keyring `lastfm_secret` entry are ignored (settings file stays parse-compatible).

## Non-goals
Hardware video decode (VAAPI/NVDEC), GStreamer / `gpui-video-player` (analyzed: same RenderImage upload path on Linux, version-pinned to gpui-pre 0.3.9, new system dependency).

## Approaches considered
1. Measured governor with size ladder (chosen): needs no detection of "GPU vs CPU", adapts to weak CPUs, no setting.
2. Static rule by adapter type: wrong, because decode is CPU-bound regardless of GPU.
3. Fixed 750: simplest, but leaves strong machines below the max the user wants.

## Out of scope / for the user
A registered Last.fm API key+secret for Talune must be supplied by the owner at build time; none is fabricated.
