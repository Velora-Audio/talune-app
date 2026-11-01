# Equalizador, visualizador, overlay, card, visuais — tidalfast canônico

Fonte: `CIoudGuy__tidalfast`. Sem cópia de código; strings curtas como evidência.

## 1. Equalizador (Settings → página EQ)

Ordem da página (`src/ui/equalizer.rs:93-148`): aviso bit-perfect → seletor Graphic/Parametric → gráfico 760×190 → preamp → crossfeed → sliders/tabela → `Your presets` → `Equalizer APO and AutoEQ profiles` → `Headphone correction (AutoEQ)` → `Remember for each output device`.

### 1.1 Núcleo DSP (`src/eq.rs`)

- 10 bandas gráficas Winamp: `60, 170, 310, 600, 1000, 3000, 6000, 12000, 14000, 16000 Hz` (`src/eq.rs:39-41`).
- Alcance gráfico/preamp `±12 dB` (`RANGE_DB`); paramétrico `±24 dB` (`src/eq.rs:42-46`). Máx `20` bandas (`MAX_BANDS`); faixa `10–22000 Hz`; Q `0.1–24` (`src/eq.rs:48-54`). Transições `GLIDE 30ms`, `FADE 25ms` (`src/eq.rs:55-59`). Com bit-perfect o estágio é pulado (`src/eq.rs:22`).
- Tipos: Peak, LowShelf, HighShelf, LowPass, HighPass, Notch, BandPass, AllPass (`src/eq.rs:71-89`).
- Preamp automático: resposta menos o maior boost (só corta o que adiciona) + limiter (`src/eq.rs:18-21`); aviso amarelo `"Bypassed while bit-perfect is on..."` (`src/ui/equalizer.rs:81-92`).

### 1.2 Gráfico (`src/ui/equalizer.rs:150-164`)

- Área `min(largura, 760) × 190`, eixo log `20–20000 Hz`; alça por banda: arrastar horizontal = frequência, vertical = ganho, roda = Q. Duplo-clique na curva adiciona banda paramétrica; duplo-clique na alça zera p/ 0 dB. Grade mostra forma de cada banda paramétrica sob a soma.
- Escala vertical adapta: `max(12, maior banda)`, teto 24 dB (`graph_range`, `src/ui/equalizer.rs:37-46`).

### 1.3 Graphic x Parametric

- Graphic: chips de preset + 10 sliders verticais (`src/ui/equalizer.rs:490-514`).
- Parametric: chips + grade 7 colunas (on/off, Type combo 110px, Frequency DragValue Hz, Gain dB 1 casa, Q 2 casas, lixeira) + `Add band` (desabilita em 20) (`src/ui/equalizer.rs:516-619`).

### 1.4 Presets

- Gráficos: `PRESETS`, 27 no total, 18 Winamp em ordem + 9 cenário app (`WINAMP_PRESET_COUNT = 18`, `src/eq.rs:731-841`): Flat, Classical, Club, Dance, Full Bass, Full Bass & Treble, Full Treble, Laptop Speakers / Headphones, Large Hall, Live, Party, Pop, Reggae, Rock, Ska, Soft, Soft Rock, Techno, Bass Booster, Bass Reducer, Treble Booster, Vocal Booster, Small Speakers, Spoken Word, Loudness, Night Listening.
- Paramétricos: `PARAMETRIC_PRESETS` (`src/eq.rs:843-849`); chips marcam atual por igualdade de bandas (`src/ui/equalizer.rs:519-530`).
- `Your presets`: chips + campo `Preset name` 180px + Save/Rename/Delete (`src/ui/equalizer.rs:635-717`).
- Import/export Equalizer APO: textarea mono 3 linhas (hint `Preamp: -6.3 dB / Filter 1: ON PK Fc 105 Hz...`), botões Import / `Copy as Equalizer APO` (`src/ui/equalizer.rs:719-765`; parser `src/eq/apo.rs`).

### 1.5 AutoEQ + extras

- `Headphone correction (AutoEQ)`: botão `Find your headphones` baixa índice do GitHub 1 vez; busca com top-8 `nome · fonte`; mostra `Loaded: {fone}` (`src/ui/equalizer.rs:767-824`).
- Crossfeed: Off/Light/Medium/Strong; mistura graves entre canais p/ fone (`src/ui/equalizer.rs:454-469`; `Crossfeed::ALL`, `src/eq.rs:186`).
- `Remember for each output device`: trocar de saída restaura o EQ dela (`src/ui/equalizer.rs:129-148`).

## 2. Espectro / visualizador

### 2.1 Nativo: removido (WIP)

- Sem `src/viz/`, sem janela visualizer, sem MilkDrop/Winamp: chaves antigas (`vis`, `milkdrop_*`, `player_bar_vis`, `winamp_*`, skins) são ignoradas na leitura e não regravadas (`src/settings.rs:1481-1516`).
- **Não observado**: presets de visualizador, qualidade, detecção de batida nativos. Não documentar como recurso atual.

### 2.2 Via plugin Luna (único caminho atual)

- Tap de áudio: `audio_tap` guarda quadros p/ FFT até `fftSize` máx (`src/audio_tap.rs:15`); arma/desarma por uso (`src/luna/canvas.rs:1768-1786`).
- API JS p/ plugins: `Analyser` com `fftSize` default `2048`, `smoothingTimeConstant 0.8`, `audioFft(n, canal)` e `audioRead`, taxa/posição/live expostos (`src/luna/js/media.js:2096-2146`; `src/luna/canvas.rs:1784-1851`). Canvas 2D com `imageSmoothingQuality` low/medium/high/pixelated (`src/luna/js/media.js:593`, `:1864-1877`).
- Posição: plugins ancoram painéis no topbar (`audio-visualizer` 48px no topbar, `src/ui/plugin_slots.rs:1473`) e barras no footer — visual = conteúdo do plugin, não do app. Qualidade/presets/beats, se existirem, são do plugin (ex. audio-visualizer), **não observados** no ref.

## 3. Overlay now-playing (fundo + vidro)

Não há janela overlay separada; "overlay" = camadas sobre a página:

- Fundo (`src/ui/player_background.rs:1-19`): modos **Blur** (default) e **Color** (Settings → Player background, default Blur, `src/settings.rs:128-134,601`). Blur = capa `blur(28px) saturate(1.3)`, quadrado `40vmax` (`--blur-upscale: 4`), crossfade `transform 1.2s cubic-bezier(.32,.72,0,1)`; Color = cor chapada da capa. Textura 256px (`images::LyricsBackdrop`).
- Scrim: `radial-gradient(120% 100% at 50% 38%, …)` + `linear-gradient(180deg, .34, .42 24%, .5 45%, .62 72%, .76)` (`src/ui/player_background.rs:436-437`). Picker mostra 2 previews lado a lado (anel 2px na escolha, `src/ui/player_background.rs:536-551`).
- Vidro barra: sobre now-playing a barra fica transparente; temas podem flutuar (`#footerPlayer` lifted, cantos/sombra) (`src/ui/player_bar.rs:59-79`).
- Compact overlay: gradiente + chrome condicional (§doc 06 §9); fila flutuante como card (`radius 12`, sombra `0/10/24`, `src/ui/queue.rs:710-740`).

## 4. Card (conceito)

Sem `src/card.rs`. Cartões observados:

- Card de fila flutuante (medidas acima).
- Cards de créditos por faixa (`src/ui/album_credits.rs:3-6`).
- Cards de diálogo/toast (doc 08). Plugins Luna pintam próprios cards via `queue_panel`, `paints_box`, `frosted` (`src/ui/queue.rs:698-713`; `src/ui/player_bar.rs:65-69`).

## 5. Capa com tilt + visuais de fundo

- Tilt (`src/ui/cover_tilt.rs:1-16`): `perspective: 1000px`, máx `5°` por eixo, some na faixa de borda 15% (`MAX_TILT/EDGE`, `:22-29`); glare radial branco até 15% (`GLARE`, `:35-45`); mola `stiffness 200 / damping 30` (`:29-30`); malha 8×8 (glare 16×16).
- Vídeo/capa animada: `animated_covers` + `video_cover` dirigem passes; giro pausa conforme passes (`src/ui/player_background.rs:355-358`).
- Luna canvas: nós com frame desenhados via `luna_canvas::show` (`src/ui/luna_canvas.rs:33-49`); por contexto GL (janela compacta tem o próprio, `:223`).

## 6. Configurações visuais (onde ficam)

- Settings → Playback: qualidade, saída/bit-perfect, formatos exclusivos, resample (`src/ui/audio_output.rs:145-243`).
- Settings → Player background: Color/Blur (+ previews) (`src/ui/player_background.rs:540-551`).
- EQ: modo, preamp, crossfeed, por-dispositivo (este doc §1).
- Compact: posição/tamanho lembrados; mín `200×200` (`src/settings.rs:278-280`).
- Temas via plugins Luna (`plugin_dom`/`plugin_slots`): cores de glifo, caixas, vidro; app expõe âncoras, não desenha tema próprio além de `Palette`.
- Tokens/motion: `Palette` dark/light + `toward()` p/ transição (`src/theme.rs:41-77`); `PLAYER_BAR_HEIGHT 88`; transições `PANEL` (fila/now-playing), `TOAST`, `CHROME .2s ease-out`, `LYRICS_LINE .46s cubic-bezier(.4,0,.2,1) +90ms` (`src/ui/compact.rs:28-33`; `src/ui/mod.rs:1265-1279`).

## 7. Ações/estados relevantes

- `SetEqMode/Band/Preamp/AutoPreamp/Bands`, `ApplyEqPreset/ApplyParametricPreset/ApplyUserEqPreset`, `SaveEqPreset/RenameUserEqPreset/DeleteUserEqPreset`, `ImportEq/ExportEq`, `LoadAutoEqIndex`, `SetEqPerDevice`, `SetPlayerBackground`, `ToggleCompactMode` (nomes por `Action`, `src/ui/equalizer.rs` + `src/model.rs:1417+`).
- Fonte: `theme::regular/medium/semibold/bold(size)`; MUI de plugins usa `Roboto, Helvetica, Arial` 14px raiz (`src/ui/luna_settings.rs:19-23`).
