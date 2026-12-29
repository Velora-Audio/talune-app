# Spike do motor de clipes (alhazen-core 0.9.2) — resultado

Máquina: Intel Iris Xe (VA-API) + RTX 4070, Linux/Wayland. Build release, `crates/clip/examples/bench`, sem janela (mede decode, conversão para BGRA e áudio puxado).

| Cenário | Backend | fps | RAM | CPU (1 núcleo) | Descartados |
|---|---|---|---|---|---|
| Clipe 1080p30, 3 min (H.264+AAC, 8 Mbps), 45 s | vaapi | 29–30 | 93 MiB estável | ~32% | 0 |
| Clipe 1080p30, 20 s, sem VA-API (driver ausente) | ffmpeg-cli | 30 | 92 MiB | ~53% | 0 |
| Capa animada 1280² 30 fps (clipe real do TIDAL), 10 s | vaapi | 30 | 82 MiB | ~27% | 0 |

Critérios do design: RAM < 1,5 GB ✔; CPU < 40% ✔ (hardware); VRAM estável: o bench não desenha (a textura é do app; ver FrameRetire); seek ✔ (`seek_chega_perto_do_alvo`); drift A/V: relógio de áudio mestre via `NullOutput` + bomba de 10 ms (`crates/clip/AUDIO.md`), não medido em ouvido.

Decisão: **adotar o alhazen-core para clipes**; migração das capas animadas é a Task 9 (depende de loop sem emenda no `Clip`).
Não medido: HEVC/AV1 reais, HLS do TIDAL, vídeo 4K, seek em arquivo remoto.
