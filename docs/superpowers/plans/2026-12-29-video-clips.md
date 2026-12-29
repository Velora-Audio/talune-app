# Clipes e vídeos longos — plano

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:subagent-driven-development (Muse executa via `muse exec`). Steps com checkbox.

**Goal:** vídeo longo (1080p+, 2–10 min) robusto no Talune, sem vazamento de memória, mantendo as capas animadas.
**Architecture:** `FrameRetire` solta texturas antigas; crate `crates/clip` embrulha `alhazen-core`; elemento GPUI do app pinta os quadros; áudio do clipe assume enquanto o motor de música pausa.
**Tech Stack:** Rust, gpui-pre 0.3.14 (vendor), alhazen-core 0.9.x (Apache-2.0), libva por dlopen.
**Spec:** `docs/superpowers/specs/2026-12-29-video-clips-design.md`

## Global Constraints
- Nunca editar `vendor/`. Só dependências com licença permissiva (MIT/Apache-2.0/BSD).
- Texto de UI em pt/en/es pelo `i18n.rs`; nunca citar variáveis de ambiente na UI.
- Terminologia: "capa animada" (loop) e "clipe" (vídeo do artista) são coisas diferentes.
- Testes: `cargo test -p talune-app -p talune-engine -p talune-clip`; nada de commit em `develop`.
- Nada de rede nos testes; fixtures pequenas versionadas.

## Review Focus
- Textura de quadro ainda em uso nunca sai do atlas (quadro some): atraso de 3 quadros.
- Troca de faixa/saída do clipe solta todas as texturas pendentes (`drain_all`).
- Clipe e música nunca tocam juntos; erro do clipe devolve o motor ao estado anterior.
- Vídeo sem faixa de áudio e vídeo com áudio mais curto que o vídeo.
- `video_tier` antigo no disco (formato atual) continua legível.

### Task 1: FrameRetire — soltar texturas de quadros antigos (urgente)
**Files:** Create `crates/app/src/frame_retire.rs`; Modify `crates/app/src/video_cover.rs`, `crates/app/src/shell/mod.rs` (pontos que pintam `cover_frame`/`detail_cover_frame`), `crates/app/src/main.rs` (mod).
**Interfaces:** Produces `pub struct FrameRetire { .. }` com `pub fn new(delay: usize) -> Self`, `pub fn push(&mut self, old: Arc<RenderImage>) -> Vec<Arc<RenderImage>>` (devolve o que já pode sair do atlas), `pub fn drain_all(&mut self) -> Vec<Arc<RenderImage>>`.
- [ ] Teste `retire_atrasa_tres_quadros`: com `delay=3`, os três primeiros `push` devolvem vazio; o quarto devolve o primeiro. `drain_all_devolve_tudo_em_ordem`.
- [ ] Implementar `FrameRetire` (fila `VecDeque`).
- [ ] Em `CoverPlayer`/consumidores: a cada quadro novo, `push(anterior)` e chamar `cx.drop_image(img, None)` para cada devolvido (como em `take_np_fade`); ao destruir o player ou trocar de capa, `drain_all` e soltar.
- [ ] Teste de integração com `RenderImage` sintético: contador de quadros pendentes nunca passa de `delay`.
- [ ] Run: `cargo test -p talune-app` → verde; commit `fix(video): solta a textura dos quadros antigos (vazamento de VRAM)`.

### Task 2: Resolução aprendida por tipo de decoder
**Files:** Modify `crates/app/src/video_quality.rs`, `crates/app/src/video_cover.rs`.
**Interfaces:** `load_tier(kind: DecoderKind)` / `save_tier(kind, tier)`, `enum DecoderKind { Hardware, Software }`; arquivo `video_tier` mantém o formato, com sufixo `-sw` para software; hardware nunca grava nem lê (sempre tier 0).
- [ ] Testes: `hardware_ignora_tier_salvo`, `software_usa_arquivo_proprio`, `arquivo_antigo_sem_sufixo_vale_para_software`.
- [ ] Implementar e ligar em `video_cover.rs`. Run suite; commit `fix(video): tier aprendido por tipo de decoder`.

### Task 3: Spike do motor — crate `crates/clip` sobre alhazen-core
**Files:** Create `crates/clip/{Cargo.toml,src/lib.rs,tests/play.rs,examples/bench.rs}`; Modify `Cargo.toml` (workspace member).
**Interfaces:** Produces `pub struct Clip`, `Clip::open(source: &str) -> Result<Clip, ClipError>`, `play/pause/seek(Duration)/set_volume(f32)`, `position() -> Duration`, `duration() -> Option<Duration>`, `poll_frame() -> Option<ClipFrame>` (`ClipFrame { width, height, bgra: Arc<[u8]>, pts }`), `poll_event() -> Option<ClipEvent>` (`Ended`, `Error(String)`).
- [ ] Fixture `crates/clip/tests/fixtures/clip-640.mp4` (H.264+AAC, 3 s, gerado com ffmpeg, < 200 KB).
- [ ] Testes: `abre_e_entrega_quadros_bgra`, `seek_chega_perto_do_alvo` (±300 ms), `fim_emite_ended`, `arquivo_inexistente_da_erro`.
- [ ] `examples/bench.rs`: toca um arquivo dado por argumento e imprime fps, RAM (VmRSS) e quadros descartados a cada segundo (usado pelo orquestrador no clipe real).
- [ ] Dependência `alhazen-core` por versão fixa (`=0.9.2`) **sem `audio-output`** (conflito de `links = "alsa"` com o `audio-out`; ver o design): `native, http, hls, vaapi, nvdec` (já no `Cargo.toml` da crate).
- [ ] **Áudio:** investigar em `/home/gusmunix/Developer/Velora Audio/labs/alhazen-core/src/audio/{mod,output}.rs` e `src/clock.rs` como obter PCM decodificado ou como sincronizar por `PlayerConfig::clock` externo; documentar a escolha em `crates/clip/AUDIO.md` e implementar `Clip` com isso (áudio pelo nosso `audio-out` se viável). Run `cargo test -p talune-clip`; commit.
- [ ] **Gate (orquestrador, GPU real):** critérios do spike do design. Falhou → registrar no ledger e abrir plano da opção C.

### Task 4: Elemento GPUI `ClipView`
**Files:** Create `crates/app/src/clip_view.rs`; Modify `crates/app/src/main.rs`.
**Interfaces:** Consumes `talune_clip::Clip`, `FrameRetire` (Task 1). Produces `ClipView::new(clip, cx) -> Entity<ClipView>` que implementa `Render` (quadro atual com `object-fit: contain`, barra de progresso, play/pause, seek por clique, volume).
- [ ] Teste de unidade da lógica de layout (`fit_contain(frame, bounds) -> Bounds`) e de `progress_from_click`.
- [ ] Implementar; a cada quadro novo `FrameRetire::push`; `Drop` solta tudo.

### Task 5: Política de áudio e tela de clipe
**Files:** Modify `crates/app/src/shell/mod.rs`, `crates/app/src/i18n.rs`.
- [ ] Teste `entrar_no_clipe_pausa_o_motor_e_sair_restaura` (lógica pura `ClipAudioPolicy`).
- [ ] Textos pt/en/es ("Clipe", "Voltar à música"); erro do clipe volta ao estado anterior.

### Task 6: Fonte do clipe
**Files:** Create `crates/app/src/clip_source.rs`.
**Interfaces:** `trait ClipSource { fn resolve(&self, video_id: &str) -> Result<String, ClipSourceError>; }` + `StubClipSource` (arquivo local de `TALUNE_CLIP_FILE`, só dev).
- [ ] Teste do stub. **Bloqueio:** o endpoint real de playback de vídeo musical está no núcleo (Velora Audio); registrar no ledger.

### Task 7: Dispositivo de decode
**Files:** Modify `crates/engine/src/h264_vaapi/mod.rs` (`nos_candidatos`).
- [ ] Teste `prefere_no_da_gpu_que_desenha` com lista de nós falsos; sem VA-API na GPU que desenha, usa o primeiro que presta.

### Task 8: Medição de vídeo longo
- [ ] Orquestrador, GPU real, clipe 1080p ≥ 3 min: registrar RAM, VRAM, CPU, fps, seek e drift em `docs/superpowers/reports/2026-12-29-clip-bench.md`.

### Task 9: Capas animadas no mesmo motor (depois das Tasks 4–5)
**Files:** Modify `crates/clip/src/lib.rs` (modo loop), `crates/app/src/video_cover.rs`; remover `crates/engine/src/h264_vaapi` e OpenH264 só depois da paridade comprovada.
- [ ] `Clip::open_loop(fonte)`: reinicia no fim sem emenda visível nem salto de memória; teste `loop_nao_vaza_ram` (3 voltas, RSS estável ± 5 MiB).
- [ ] `CoverPlayer` passa a usar `Clip` (um só motor). Gate: capa 1280² a 30 fps com CPU ≤ à do `CoverPlayer` atual (medido: ~27% de um núcleo no bench).
- [ ] Remoção do decode próprio e `video_quality`/governador, somente após o gate; commit separado.
