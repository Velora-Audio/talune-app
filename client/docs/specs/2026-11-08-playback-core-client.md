# Spec: playback-commands + playback-events (talune-client)

## Capability Map aprovada

| module id | Responsabilidade | Depende de |
|---|---|---|
| playback-commands | play/pause/resume/stop/seek/next/previous + status/queue_status via shell | talune-protocol wire v1.15, talune-engine-dispatch S0-S9, talune-engine-pipe |
| playback-events | ponte continua playback.state/track.started/track.ended/position/queue.changed sem JSON cru no WebView | playback-commands |
| playback-track | metadados track TrackDetail v1.13 + capa ImageTemplate | playback-events |
| playback-queue | queue.get/set/shuffle/unshuffle + source/repeat | playback-commands |
| playback-quality | volume.set+force/volume_forced, quality.set, exclusive.set, devices.list/select, output/converted/fallback/bit_perfect | playback-commands |

Build order: playback-commands -> playback-events -> track, queue, quality em paralelo. Fora do 0.1: lyrics normalizada, settings.*, mute.

## Objective

Ligar playback do core ao cliente Tauri+Svelte sem reimplementar regra no cliente. UI envia intencao, exibe o que core devolve (R1/R2/R6/R8). Usuario aperta play/pause/next/previous/seek na barra Tocador. Sucesso: funciona via pipe Windows e dispatch macOS, posicao continua, sem segredo no WebView.

## Tech Stack

talune-protocol v1.15 methods STATUS,PLAY,PAUSE,RESUME,STOP,SEEK,NEXT,PREVIOUS,QUEUE_GET events PLAYBACK_STATE,TRACK_STARTED,TRACK_ENDED,POSITION,QUEUE_CHANGED payloads StatusSnapshot,PlaybackState,TrackStarted. Cliente Tauri 2 + Svelte 5 runes, hash router, CSS puro + tokens talune-design. Sem fork de tipo.

## Commands

```powershell
cd talune-client
npm ci
npm run check
npm run test
npm run build
npm run lint:css
cd src-tauri
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

## Project Structure

src-tauri/src/engine.rs request Windows pipe / macOS dispatch / fake; src-tauri/src/commands/mod.rs DTOs; src-tauri/build.rs lista fechada; src-tauri/capabilities/main.json allow-<comando>; src/lib/ipc/commands.ts+types.ts wrappers 1:1; src/lib/tocador/Tocador.svelte.ts aplicar(status); src/lib/ipc/modoTocador.svelte.ts.

## Code Style

Sem comentario novo. Comando e intencao 1:1 com wire, DTO explicito sem segredo. Ex: queue_play(track_id?) -> QueueStatus. UI nunca infere campo; ausente desabilita controle.

## Testing Strategy

vitest: Tocador.test.ts, maquinaSeek/Volume, modoTocador, boundary.test.ts varrendo segredos e {@html}. cargo test src-tauri: queue_status_of, erro engine_unavailable/timeout/protocol. FakeDaemon + fixtures talune-protocol/fixtures como oraculo. Manual TALUNE_FAKE=1 vs pipe real.

## Boundaries

- Always: spec antes de codigo, DTO sem segredo, capability por comando, CSP sem wildcard, status/rota atualizados.
- Ask first: comando tocando device_id/mode/output/converted/fallback, afrouxar CSP p/ blob:, trocar roteador/shell, unwrap/panic producao.
- Never: catalogo/auth/fila/decode no cliente, mapear metodo no root, token/JWT/device_code/URL assinada no WebView/disco/log, copiar labs/refs ou arquivados, bypass DRM, GPL/AGPL.

## Success Criteria

- queue_status/play/pause/next/previous/seek/stop pedem metodo certo tipado, tratam unsupported_method/unauthorized/invalid_request.
- eventos playback.state/position/track.started/ended viram emit talune://queue-status continuo ~1/s em Playing, congelado com buffering=true, sem JSON cru.
- Tocador.aplicar interpola posicao, repeat/sourceTitle/quality/volume/volumeForced/buffering do core.
- Gate verde check/test/build+lint:css + fmt/clippy/test.
- project-map.json so se mudar dono; CHANGELOG+status se mudar comportamento.

## Volume durante o gesto (referência tidalfast, só comportamento)

Referência lida em `labs/refs/CIoudGuy__tidalfast` (somente leitura, sem cópia): o `vertical_slider` de `player_utility.rs` emite `SliderEvent::Dragging(v)` a cada frame com o ponteiro pressionado (antes mesmo do limiar de arrasto) e `SliderEvent::Committed(v)` no soltar, no clique, na roda e no teclado; `player_bar.rs` responde com `PreviewVolume` durante (aplica barato e contínuo no alvo local, sem persistir; alvo remoto só no soltar) e `SetVolume` no commit (com persistência).

O Talune traz o mesmo desenho com os meios daqui: o `Trilho` emite `aoArrastar` a cada `pointermove` (e ao pressionar) e `aoSoltar` no soltar; o `Volume` liga os dois em `definirVolume`/`confirmarVolume` no `Tocador`. `definirVolume` atualiza o visual na hora e envia `player_volume` → `volume.set` com coalescência de 75 ms (`INTERVALO_ENVIO_VOLUME_MS`: o primeiro movimento envia na hora, o resto guarda o último e descarrega na janela); `confirmarVolume` descarrega o pendente no soltar sem esperar a janela. O throttle existe porque cada envio é um invoke Tauri com round-trip de status (a referência usa canal in-process, por isso não precisa dele); 75 ms limita a ~13 envios/s sem atraso perceptível. Não há distinção por alvo como na referência porque não há alvo remoto: volume travado desabilita o controle em vez de adiar. Teclado, roda, `aria` do slider e `prefers-reduced-motion` (só o polegar anima) seguem inalterados.

## Open Questions

1. QueueStatus achatado ou estendido com title/artist/album/imageId v1.13 nesta fatia?
2. previous <3s reinicia ou volta? (core, dono).
3. bit_perfect/output entram ja ou seguem descartados ate B5?
4. lyrics/fila viram spec propria?
