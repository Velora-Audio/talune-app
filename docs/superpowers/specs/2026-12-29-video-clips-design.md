# Clipes e vídeos longos no Talune — design

## Intenção
O Talune vai tocar **clipes e vídeos de artista** (2–10 min, 1080p ou mais), além das capas animadas (loops curtos). Vídeo é recurso permanente. O decode H.264 próprio por VA-API (`crates/engine/src/h264_vaapi`) serve ao loop da capa; vídeo longo exige seek, áudio sincronizado, HLS, outros codecs e memória estável.

## Evidências (labs em `/home/gusmunix/Developer/Velora Audio/labs`)
- Todos os players estudados soltam a textura do quadro anterior (`drop_image`): gpui-video-player (MIT), Plays (MIT), flick (MIT), alhazen-gpui (Apache-2.0). O alhazen o faz com atraso de N quadros (`Retired`), para não soltar uma textura ainda em uso. O Talune **não solta** os quadros do vídeo: medido a ~200 MiB/s de VRAM em 1280² (843→2635 MiB em 9 s; picos de 7,1 GiB numa placa de 8 GiB).
- Ninguém no Linux faz decode+cor 100% na GPU através do `RenderImage` do GPUI: todos passam por BGRA em memória. O flick contorna com patch no renderer (blade) — fora do nosso alcance (vendor/ não se edita).
- `alhazen-core` (Apache-2.0, v0.9.2, ~47 mil linhas, **sem dependência de GPUI**): VA-API (H.264, HEVC, AV1 no código; README: H.264/VP9/VP8 em AMD/Intel), NVDEC, VideoToolbox, Media Foundation, HLS com ABR e áudio separado, seek, saída de áudio com sync pelo áudio, descarte de quadro atrasado, DMA-BUF. `alhazen-gpui` depende de `gpui 0.2.2` (crates.io), **incompatível** com o nosso gpui-pre 0.3.14: usamos o core, não o widget.
- Decode por VA-API na Iris Xe: o nó DRM é o primeiro com perfil H.264 VLD (`renderD128` = Intel). A NVIDIA proprietária não expõe VA-API; por isso o vídeo é na Intel e o desenho na RTX (a cada quadro 1280² cruza a PCIe: ~6,5 MB).
- Os clipes de capa vêm como MP4 de `resources.tidal.com` (core `talune-api/src/videos.rs`, cache de 50 GiB). O formato de **vídeo musical** (HLS? MP4?) ainda não é conhecido no app: a API do núcleo (fora deste repo) não tem endpoint de reprodução de vídeo.

## Metas
M1 sem vazamento de VRAM/RAM em vídeo longo; M2 1080p fluido (fps do clipe) com CPU baixa; M3 seek/pausa/volume; M4 áudio e vídeo sincronizados; M5 queda graciosa (software) sem travar a UI; M6 licença permissiva só.
## Não metas
HDR, legendas, Chromecast/AirPlay, editar `vendor/`.

## Abordagens
A. Crescer o VA-API próprio: controlamos tudo, mas reescrevemos HLS/seek/HEVC/AV1/sync. Rejeitada.
B. **`alhazen-core` como motor dos clipes + elemento GPUI nosso** (escolhida): reaproveita a parte difícil, sem acoplar ao GPUI errado; risco = projeto jovem.
C. libmpv (flick): maduro, mas dependência de sistema e licença a verificar; plano B.
D. GStreamer (gpui-video-player): preso ao gpui 0.3.9 e pesado. Rejeitada.

## Decisões (decididas por Claude, delegadas pelo usuário)
1. Capas animadas ficam no `CoverPlayer` atual; clipes usam crate nova `crates/clip` (fachada sobre `alhazen-core`). Se o spike falhar nos critérios, cai para C.
2. Áudio: ao entrar em clipe o motor de música **pausa** e o clipe toca o próprio áudio pelo alhazen (sync pelo áudio dele); ao sair, o motor volta. O controle de volume da UI vale para ambos.
3. Quadros enviados como `RenderImage` passam por uma fila de aposentadoria (`FrameRetire`, atraso de 3 quadros) que chama `drop_image`.
4. `video_tier` aprendido passa a ser chave por tipo de decoder; com hardware ele é ignorado (vale 1280).
5. Dispositivo de decode: preferir o nó VA-API da mesma GPU que desenha; se não houver VA-API lá (NVIDIA), usar qualquer outro. A UI não mostra variável de ambiente.
6. O endpoint de playback de vídeo musical vive no núcleo (Velora Audio), fora deste repo: o app define a trait `ClipSource` e um stub; integração real depende do núcleo.

## Achados de integração (2026-12-29, verificados com `cargo check`)
- `alhazen-core` com `audio-output` puxa `cpal 0.18` → `alsa 0.11` → `alsa-sys 0.4`; o nosso `audio-out` usa `alsa 0.12` → `alsa-sys 0.6`. Cargo permite um só `links = "alsa"`: **não compila junto**. Por isso a crate `talune-clip` usa o core **sem `audio-output`**.
- `rav1d` (AV1 do core) exige `nasm`: adicionado ao `flake.nix` (build-dependencies).
- `PlayerConfig.clock: Option<Arc<dyn Clock>>` permite relógio externo. A decisão 2 (áudio do clipe pelo alhazen) fica **revista**: o clipe usa o nosso `audio-out`; o spike verifica se o core entrega PCM decodificado (ou se o relógio externo basta) e, não havendo, avalia alinhar a versão do `alsa` do `audio-out` com a do cpal (0.11).

## Critérios do spike (Task 3)
Clipe real de 1080p/3 min: pico de RAM < 1,5 GB, VRAM estável (±100 MiB em 60 s), CPU < 40% de um núcleo, seek < 500 ms, drift A/V < 80 ms. Falhou: opção C.
