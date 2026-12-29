//! A capa animada (`videoCover` do álbum): um clipe H.264 mudo em loop
//! sobre a capa, só com "Capas animadas" ligada e um decodificador por
//! perto. O loop roda na cadência nativa do clipe (ou 30 fps quando o
//! mp4 não revela a sua) no detail do álbum e no now-playing; a
//! barra/pill ficam na capa fixa por ora. Fora do gate, só a capa
//! fixa — todo erro do `h264` do motor pede a fixa.
//!
//! Proveniência: padrão portado do TidalGPUI (mesmo autor, sem LICENSE
//! próprio na origem) e adaptado a `talune-engine`/`talune-model` — ver
//! `THIRD-PARTY.md` na raiz. O mecanismo é o mesmo da webview: o loop
//! só aparece com a preferência ligada e some sem ela.

use std::path::Path;
use std::sync::{
    Arc, OnceLock,
    atomic::{AtomicBool, AtomicU64, Ordering},
};
use std::time::{Duration, Instant};

use gpui_kit::RenderImage;
use talune_clip::{Clip, ClipEvent, ClipFrame};
use talune_engine::h264::Frame;
use talune_engine::h264_vaapi::AnyDecoder;

use crate::frame_retire::FrameRetire;
use crate::video_quality::{Decision, Governor};

/// Quantos quadros aposentados seguem no atlas antes do `drop_image`:
/// a GPU ainda pode estar amostrando a textura recém-substituída.
const APOSENTO_ATRASO: usize = 3;

/// Os parâmetros do `avcC`: SPS, PPS e o tamanho do prefixo dos NALs.
type ParametrosAvcc = (Vec<Vec<u8>>, Vec<Vec<u8>>, usize);

/// O quadrado do detail de álbum em que o loop aparece, em pixels
/// (espelha o tamanho pintado no detail da shell).
pub const DETAIL_COVER_PX: u32 = 224;

/// O tamanho pedido para o now-playing fullscreen, em pixels: o teto
/// servido (1280), sem downscale na tira. A decodificação roda numa
/// thread de fundo (ver [`CoverPlayer`]), então a resolução não trava a UI.
pub const NOW_PLAYING_COVER_PX: u32 = 1280;

/// Onde o loop mudo aparece — cada superfície pede o tamanho servido
/// do seu quadrado (a miniatura da barra/pill, a capa do detail); só o
/// now-playing fullscreen pede o teto (1280), sem downscale na tira.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoverSurface {
    Detail,
    NowPlaying,
    Player,
}

/// Os pixels do quadrado de `surface`; na barra/pill é o tamanho da
/// miniatura do tocador (`player_px`, o `COVER_PLAYER` da shell).
pub fn surface_pixels(surface: CoverSurface, player_px: u32) -> u32 {
    match surface {
        CoverSurface::Detail => DETAIL_COVER_PX,
        CoverSurface::NowPlaying => NOW_PLAYING_COVER_PX,
        CoverSurface::Player => player_px,
    }
}

/// Cadência padrão do loop mudo, em quadros por segundo: só vale quando
/// o mp4 não revela o fps real (ele vem do `mdhd`/`stts`; ver fps_do_mp4).
pub const LOOP_FPS: f64 = 30.0;

/// Quantos quadros decodificados o stream segura de uma vez (só o atual):
/// o resto é descartado para trás e re-decodificado do IDR no wrap, então
/// a RAM fica dentro do [`STREAM_BYTES`] qualquer que seja a duração —
/// o clipe inteiro aparece, sem o teto antigo de 330 quadros.
pub const STREAM_AHEAD: usize = 2;

/// O teto de quadros decodificados por tick do relógio: a recuperação de
/// atraso converge a até 4× sem congelar a UI (ver `show_elapsed`).
pub const CATCH_UP_FRAMES: usize = 4;

/// O teto de RAM do stream (NALs guardados + quadros residentes): o clipe
/// de 10 s no teto servido de 1280 (~6,25 MB por quadro RGBA) só cabe
/// inteiro decodificando sob demanda — a tira antiga cortava em ~41.
pub const STREAM_BYTES: usize = 256 * 1024 * 1024;

/// O tamanho servido por quadro no detail/barra (o `img` escala o resto
/// na pintura): cada quadro do stream sai neste tamanho, sem upscale —
/// só o que passa dele é reduzido. No fullscreen sai o nativo.
pub const LOOP_STORE_PX: u32 = 320;

/// Se um descodificador H.264 está por perto (VA-API primeiro, OpenH264
/// de reserva, abertos em tempo de execução): sem nenhum dos dois, só a
/// capa fixa. A sonda abre a biblioteca uma vez por processo.
pub fn decoder_present() -> bool {
    static CACHE: OnceLock<bool> = OnceLock::new();
    *CACHE.get_or_init(|| {
        if AnyDecoder::load_best().is_some() {
            true
        } else {
            log::warn!("VA-API e OpenH264 ausentes; capas animadas ficam na fixa");
            false
        }
    })
}

/// O loop mudo sobre a capa: a URL do mp4 da `videoCover` no menor
/// tamanho servido que cobre `pixels`. Só sai com "Capas animadas"
/// ligada, um uuid e um decodificador; fora disso, `None` — e quem
/// chama pinta só a capa fixa.
pub fn loop_url(uuid: Option<&str>, enabled: bool, pixels: u32) -> Option<String> {
    if !enabled || !decoder_present() {
        return None;
    }
    let uuid = uuid.filter(|uuid| !uuid.is_empty())?;
    Some(talune_model::video_cover_url(
        uuid,
        talune_model::video_cover_size(pixels),
    ))
}

/// O tamanho servido embutido na URL (`…/640x640.mp4`): o que a chave
/// do cache em disco usa; fora do padrão, o teto (1280).
pub fn size_da_url(url: &str) -> u32 {
    let cauda = url.rsplit('/').next().unwrap_or(url);
    let base = cauda.rsplit_once('.').map(|(b, _)| b).unwrap_or(cauda);
    match base.split_once('x') {
        Some((largura, altura)) => match (largura.parse::<u32>(), altura.parse::<u32>()) {
            (Ok(lado), Ok(outro)) if lado == outro && lado > 0 => lado,
            _ => NOW_PLAYING_COVER_PX,
        },
        None => NOW_PLAYING_COVER_PX,
    }
}

/// Cadência efetiva do loop: a nativa do clipe quando sã (1–240 fps,
/// o mesmo intervalo aceito do `mdhd`/`stts`), senão o padrão de 30.
pub fn effective_fps(fps: f64) -> f64 {
    if fps.is_finite() && (1.0..=240.0).contains(&fps) {
        fps
    } else {
        LOOP_FPS
    }
}

/// O quadro que o relógio pede `elapsed` após o começo do loop:
/// `floor(elapsed * fps) % len` — acordar atrasado pula para o quadro
/// certo em vez de acumular atraso (sem câmera lenta). Tira vazia: 0.
pub fn frame_index_at(elapsed: Duration, fps: f64, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let quadro = (elapsed.as_secs_f64() * effective_fps(fps)).floor();
    (quadro as usize) % len
}

/// De onde sai o uuid do loop em cada superfície: o detail anima só
/// com o clipe do álbum aberto, o now-playing só com o da faixa atual
/// e a barra/pill ficam na capa fixa por ora (`Player` → `None`, sem
/// vazar o clipe de outra superfície). Uuid vazio conta como ausente.
pub fn surface_uuid<'a>(
    surface: CoverSurface,
    detail: Option<&'a str>,
    player: Option<&'a str>,
) -> Option<&'a str> {
    match surface {
        CoverSurface::Detail => detail.filter(|uuid| !uuid.is_empty()),
        CoverSurface::NowPlaying => player.filter(|uuid| !uuid.is_empty()),
        CoverSurface::Player => None,
    }
}

/// O loop mudo em streaming: guarda NALs demuxados, decodificador e
/// posição, decodificando para frente sob demanda. A shell puxa pelo
/// relógio os quadros devidos (`show_elapsed`, mesma semântica do
/// `frame_index_at` sobre a duração cheia) sem acumular atraso; no wrap,
/// o reset volta ao começo, onde a AU 0 carrega SPS/PPS + IDR e
/// ressincroniza o decodificador. Só o quadro atual reside decodificado
/// (decode-ahead limitado); a troca de faixa aposenta o stream pelo
/// `cancel`, e qualquer falha na construção vira `None` (capa fixa).
pub struct CoverStream {
    url: String,
    fps: f64,
    started: Instant,
    /// A duração cheia em quadros: o relógio faz `frame_index_at` sobre ela.
    total: usize,
    /// Quadros emitidos até aqui; o atual é `(emitidos - 1) % total`.
    emitidos: usize,
    /// O único quadro decodificado residente (o pintado agora).
    atual: Option<Arc<RenderImage>>,
    atual_bytes: usize,
    fonte: Fonte,
    surface: CoverSurface,
    cancel: Arc<AtomicBool>,
    /// Durações de cada `proximo_quadro` desde a última coleta: a thread
    /// de fundo mede, o `CoverPlayer` recolhe e alimenta o governador.
    decodes: Vec<Duration>,
}

/// O decodificador atravessando threads por movimento exclusivo: montado na
/// task de fundo (`runtime::spawn` exige `Send` no resultado), consumido sob
/// demanda na thread de UI, sempre via `&mut` e nunca compartilhado. `Send`
/// é seguro neste embrulho dentro do app; `Sync` segue proibido.
struct DecoderNaThread(AnyDecoder);

// Ver `DecoderNaThread`: viagem entre threads só por movimento exclusivo.
unsafe impl Send for DecoderNaThread {}

/// Um mp4 encenado em arquivo só para abrir o `Clip` (que lê de caminho
/// ou URL, nunca de bytes): some do disco com o stream, por melhor esforço.
struct ArquivoTemporario {
    caminho: std::path::PathBuf,
}

impl ArquivoTemporario {
    /// Grava os bytes num arquivo único do diretório temporário, com
    /// extensão `.mp4` para a sonda de contêiner do motor acertar.
    fn grava(bytes: &[u8]) -> Option<Self> {
        static CONTADOR: AtomicU64 = AtomicU64::new(0);
        let caminho = std::env::temp_dir().join(format!(
            "talune-capa-{}-{}.mp4",
            std::process::id(),
            CONTADOR.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&caminho, bytes).ok()?;
        Some(Self { caminho })
    }
}

impl Drop for ArquivoTemporario {
    fn drop(&mut self) {
        std::fs::remove_file(&self.caminho).ok();
    }
}

/// De onde sai cada quadro do stream: o `Clip` (o motor dos clipes, em
/// loop mudo) é a preferência; o caminho real alimenta as access units
/// demuxadas no decodificador próprio quando o `Clip` falha; o fake (só
/// em testes) gera o quadro i sob demanda, sem pré-carregar nada.
enum Fonte {
    Real {
        aus: Vec<Vec<u8>>,
        decoder: DecoderNaThread,
        cursor: usize,
    },
    Clipe {
        /// Em caixa: o `Clip` é a variante grande (fios e filas do motor).
        clip: Box<Clip>,
        /// Descartados vistos na última coleta: o `Clip` descodifica em
        /// fios próprios, então o atraso dele aparece aqui, não no
        /// tempo da puxada (ver `take_decode_samples`).
        descartados: u64,
        /// O encenado desta fonte, quando os bytes vieram sem arquivo.
        _temp: Option<ArquivoTemporario>,
    },
    #[cfg(test)]
    Fake {
        gerar: Box<dyn FnMut(usize) -> Frame + Send>,
    },
}

/// O próximo quadro bruto: RGB do descodificador próprio ou BGRA do `Clip`.
enum QuadroCru {
    Rgb(Frame),
    Bgra(ClipFrame),
}

impl QuadroCru {
    fn dimensoes(&self) -> (u32, u32) {
        match self {
            QuadroCru::Rgb(f) => (f.width, f.height),
            QuadroCru::Bgra(q) => (q.width, q.height),
        }
    }
}

impl CoverStream {
    /// Monta o stream dos bytes baixados, com o `Clip` (loop mudo sobre
    /// um arquivo encenado) primeiro e o decode próprio como reserva.
    /// O primeiro quadro sai aqui mesmo, ainda na task de fundo. `None`
    /// em qualquer falha ou com `cancel` marcado (capa fixa).
    pub fn from_bytes(
        url: &str,
        bytes: &[u8],
        cancel: Arc<AtomicBool>,
        surface: CoverSurface,
    ) -> Option<Self> {
        if let Some(stream) = Self::tenta_clipe(url, bytes, None, Arc::clone(&cancel), surface) {
            return Some(stream);
        }
        Self::from_bytes_legado(url, bytes, cancel, surface)
    }

    /// Como [`CoverStream::from_bytes`], mas o `Clip` abre direto do mp4
    /// já guardado em `caminho` (o cache em disco da shell), sem encenar
    /// outra cópia; a reserva segue lendo dos `bytes` em memória.
    pub fn from_bytes_com_arquivo(
        url: &str,
        bytes: &[u8],
        caminho: &Path,
        cancel: Arc<AtomicBool>,
        surface: CoverSurface,
    ) -> Option<Self> {
        if let Some(stream) =
            Self::tenta_clipe(url, bytes, Some(caminho), Arc::clone(&cancel), surface)
        {
            return Some(stream);
        }
        Self::from_bytes_legado(url, bytes, cancel, surface)
    }

    /// O stream sobre o motor dos clipes: abre o loop mudo no arquivo do
    /// cache (ou num encenado, quando só há bytes) e espera o primeiro
    /// quadro, que a abertura descodifica em fundo. `None` quando o `Clip`
    /// não abre, não informa a duração ou não entrega o primeiro quadro
    /// em 5 s — quem chama cai na reserva.
    fn tenta_clipe(
        url: &str,
        bytes: &[u8],
        caminho: Option<&Path>,
        cancel: Arc<AtomicBool>,
        surface: CoverSurface,
    ) -> Option<Self> {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        // A cadência do relógio sai do mp4 como antes; o `Clip` não a informa.
        let fps = if is_mp4(bytes) {
            fps_do_mp4(bytes)
        } else {
            None
        }
        .unwrap_or(LOOP_FPS);
        let fps = effective_fps(fps);
        let temp = match caminho {
            Some(_) => None,
            None => Some(ArquivoTemporario::grava(bytes)?),
        };
        let fonte = match caminho {
            Some(p) => p.to_string_lossy().into_owned(),
            None => temp.as_ref()?.caminho.to_string_lossy().into_owned(),
        };
        let clip = Clip::open_loop(&fonte).ok()?;
        let duracao = clip.duration()?;
        // A volta cheia em quadros, para o relógio (`frame_index_at`):
        // o `Clip` recomeça sozinho no fim, e o `emitidos` segue contando.
        let total = (duracao.as_secs_f64() * fps).round() as usize;
        if total == 0 {
            return None;
        }
        let mut stream = Self {
            url: url.to_string(),
            fps,
            started: Instant::now(),
            total,
            emitidos: 0,
            atual: None,
            atual_bytes: 0,
            fonte: Fonte::Clipe {
                clip: Box::new(clip),
                descartados: 0,
                _temp: temp,
            },
            surface,
            cancel: Arc::clone(&cancel),
            decodes: Vec::new(),
        };
        let inicio = Instant::now();
        loop {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            if stream.next_frame().is_some() {
                break;
            }
            if inicio.elapsed() > Duration::from_secs(5) {
                return None;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        log::info!(
            target: "talune_app::perf",
            "capa animada no Clip: {} quadros a {:.2} fps",
            stream.total(),
            stream.fps,
        );
        Some(stream)
    }

    /// Monta o stream dos bytes baixados (mp4 demuxado, ou Annex B cru):
    /// só separa as access units e abre o decodificador — o primeiro
    /// quadro sai aqui mesmo, ainda na task de fundo. `None` em qualquer
    /// falha ou com `cancel` marcado (capa fixa).
    fn from_bytes_legado(
        url: &str,
        bytes: &[u8],
        cancel: Arc<AtomicBool>,
        surface: CoverSurface,
    ) -> Option<Self> {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let fps = if is_mp4(bytes) {
            fps_do_mp4(bytes)
        } else {
            None
        }
        .unwrap_or(LOOP_FPS);
        let aus = access_units(bytes)?;
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        // A VA-API primeiro, a OpenH264 de reserva: o governador mede o
        // `decode` de qualquer um (ver `avancar`), então nada muda abaixo.
        let decoder = AnyDecoder::load_best()?;
        // Um stream por faixa: o tipo do descodificador sai uma vez só
        // por processo para não inundar o log a cada faixa.
        static LOGOU_DESCODIFICADOR: std::sync::Once = std::sync::Once::new();
        LOGOU_DESCODIFICADOR.call_once(|| {
            log::info!(
                target: "talune_app::perf",
                "capa animada: descodificador {}",
                if decoder.is_hardware() {
                    "VA-API (hardware)"
                } else {
                    "OpenH264 (programa)"
                }
            );
        });
        let total = aus.len();
        let mut stream = Self {
            url: url.to_string(),
            fps: effective_fps(fps),
            started: Instant::now(),
            total,
            emitidos: 0,
            atual: None,
            atual_bytes: 0,
            fonte: Fonte::Real {
                aus,
                decoder: DecoderNaThread(decoder),
                cursor: 0,
            },
            surface,
            cancel,
            decodes: Vec::new(),
        };
        stream.next_frame()?;
        debug_assert!(stream.bytes_estimados() <= STREAM_BYTES);
        log::info!(
            target: "talune_app::perf",
            "capa animada em streaming: {} quadros a {:.2} fps (~{} bytes)",
            stream.total(),
            stream.fps,
            stream.bytes_estimados(),
        );
        Some(stream)
    }

    /// Uma fita de teste com `total` quadros gerados sob demanda.
    #[cfg(test)]
    pub fn fake(
        url: String,
        fps: f64,
        total: usize,
        surface: CoverSurface,
        cancel: Arc<AtomicBool>,
        gerar: Box<dyn FnMut(usize) -> Frame + Send>,
    ) -> Self {
        assert!(total > 0);
        let mut stream = Self {
            url,
            fps: effective_fps(fps),
            started: Instant::now(),
            total,
            emitidos: 0,
            atual: None,
            atual_bytes: 0,
            fonte: Fonte::Fake { gerar },
            surface,
            cancel,
            decodes: Vec::new(),
        };
        stream
            .next_frame()
            .expect("a fita fake sempre abre no quadro 0");
        stream
    }

    /// O instante em que o stream começou (base do relógio do timer).
    pub fn started_at(&self) -> Instant {
        self.started
    }

    /// A duração cheia em quadros.
    pub fn total(&self) -> usize {
        self.total
    }

    /// O índice do quadro atual (0 quando ainda não há quadro).
    fn pos(&self) -> usize {
        if self.atual.is_none() || self.total == 0 {
            return 0;
        }
        (self.emitidos - 1) % self.total
    }

    /// Quantos quadros decodificados residem (só o atual, no máximo).
    fn quadros_residentes(&self) -> usize {
        usize::from(self.atual.is_some())
    }

    /// RAM estimada do stream: NALs guardados + quadro residente (no
    /// `Clip`, só o residente: o motor guarda o resto por dentro).
    fn bytes_estimados(&self) -> usize {
        let aus = match &self.fonte {
            Fonte::Real { aus, .. } => aus.iter().map(Vec::len).sum::<usize>(),
            Fonte::Clipe { .. } => 0,
            #[cfg(test)]
            Fonte::Fake { .. } => 0,
        };
        aus + self.atual_bytes
    }

    /// Decodifica o próximo quadro da fita (dá a volta no fim, do IDR) e
    /// o promove a atual. `None` com `cancel` marcado ou em falha — quem
    /// chama mantém o último quadro pintado.
    pub fn next_frame(&mut self) -> Option<Arc<RenderImage>> {
        self.avancar(true)
    }

    /// Decodifica o próximo quadro; `converter` falso só avança o
    /// decodificador (quadros intermediários da recuperação de atraso não
    /// pagam o RGBA nem a textura, que é o custo dominante no 1280²).
    fn avancar(&mut self, converter: bool) -> Option<Arc<RenderImage>> {
        if self.cancel.load(Ordering::Relaxed) {
            return None;
        }
        let t0 = Instant::now();
        let quadro = self.proximo_quadro()?;
        let t_dec = t0.elapsed();
        self.decodes.push(t_dec);
        if !converter && self.atual.is_some() {
            self.emitidos += 1;
            return self.atual.clone();
        }
        let (imagem, bytes) = match &quadro {
            QuadroCru::Rgb(frame) => imagem_do_frame(frame, self.surface)?,
            QuadroCru::Bgra(quadro) => imagem_do_clip_frame(quadro, self.surface)?,
        };
        if self.emitidos > 0 && self.emitidos.is_multiple_of(120) {
            let (largura, altura) = quadro.dimensoes();
            log::info!(
                target: "talune_app::perf",
                "capa animada: {largura}x{altura} decode={t_dec:?}",
            );
        }
        self.atual = Some(imagem.clone());
        self.atual_bytes = bytes;
        self.emitidos += 1;
        debug_assert!(self.quadros_residentes() <= STREAM_AHEAD);
        Some(imagem)
    }

    /// O próximo quadro bruto da fonte: no caminho real, alimenta AUs até
    /// sair um quadro (pula o que não rende); no fim da fita, volta ao
    /// começo (reset no primeiro IDR). No `Clip`, puxa o quadro novo do
    /// loop (o recomeço é por dentro do motor).
    fn proximo_quadro(&mut self) -> Option<QuadroCru> {
        match &mut self.fonte {
            Fonte::Real {
                aus,
                decoder,
                cursor,
            } => {
                let mut voltas = 0;
                loop {
                    if *cursor >= aus.len() {
                        // Fim da fita: recomeça do começo, onde a AU 0
                        // carrega SPS/PPS + IDR e ressincroniza.
                        *cursor = 0;
                        voltas += 1;
                        if voltas > 1 {
                            return None;
                        }
                    }
                    let au = &aus[*cursor];
                    *cursor += 1;
                    if self.cancel.load(Ordering::Relaxed) {
                        return None;
                    }
                    match decoder.0.decode(au) {
                        Ok(Some(quadro)) => return Some(QuadroCru::Rgb(quadro)),
                        Ok(None) => continue,
                        Err(_) => return None,
                    }
                }
            }
            Fonte::Clipe { clip, .. } => {
                let quadro = clip.poll_frame()?;
                // Erro fatal do motor não trava o relógio em silêncio.
                while let Some(evento) = clip.poll_event() {
                    if let ClipEvent::Error(detalhe) = evento {
                        log::warn!("capa animada no Clip: {detalhe}");
                    }
                }
                Some(QuadroCru::Bgra(quadro))
            }
            #[cfg(test)]
            Fonte::Fake { gerar } => Some(QuadroCru::Rgb(gerar(self.emitidos % self.total))),
        }
    }

    /// Avança em direção ao quadro que o relógio pede `elapsed` após o
    /// começo (para frente ou dando a volta), decodificando o caminho —
    /// no máximo [`CATCH_UP_FRAMES`] por chamada, porque decodificar roda
    /// na thread da UI e a recuperação sem teto congela a janela (271
    /// quadros num tick só, cada atraso piorando o próximo). Atrás do
    /// relógio, o vídeo corre a até 4× até alcançar, sem espiral. Devolve
    /// se o quadro mudou (a shell só repinta nesse caso).
    /// Seguir o relógio é o que mostra cada quadro quando a
    /// descodificação está folgada e salta quadros quando ela atrasa —
    /// por isso não há flag de "mostrar tudo": o relógio já decide.
    pub fn show_elapsed(&mut self, elapsed: Duration) -> bool {
        if self.cancel.load(Ordering::Relaxed) {
            return false;
        }
        let alvo = frame_index_at(elapsed, self.fps, self.total);
        if self.atual.is_some() && self.pos() == alvo {
            return false;
        }
        let mut mudou = false;
        for i in 0..CATCH_UP_FRAMES {
            if self.atual.is_some() && self.pos() == alvo {
                break;
            }
            let falta = (alvo + self.total - self.pos()) % self.total;
            // O último da rodada sempre converte: atrasado (decode mais
            // lento que o relógio), o quadro ainda precisa aparecer.
            let ultimo = i + 1 == CATCH_UP_FRAMES;
            match self.avancar(falta <= 1 || ultimo) {
                Some(_) => mudou = true,
                None => break,
            }
        }
        debug_assert!(self.quadros_residentes() <= STREAM_AHEAD);
        mudou
    }

    /// Recolhe as durações de `proximo_quadro` acumuladas desde a
    /// última coleta, para o governador do `CoverPlayer`. No `Clip`, a
    /// puxada é barata (o decode roda em fios do motor) e o atraso real
    /// aparece no descarte de quadros tardios: quando ele cresce, uma
    /// amostra acima do orçamento segue junto para o governador.
    pub fn take_decode_samples(&mut self) -> Vec<Duration> {
        let mut amostras = std::mem::take(&mut self.decodes);
        if let Fonte::Clipe {
            clip, descartados, ..
        } = &mut self.fonte
        {
            let agora = clip.dropped_frames();
            if agora > *descartados {
                *descartados = agora;
                amostras.push(Duration::from_secs_f64(2.0 / self.fps));
            }
        }
        amostras
    }

    /// Se o quadro sai do hardware (a escada começa no topo com VA-API).
    pub fn is_hardware(&self) -> bool {
        match &self.fonte {
            Fonte::Real { decoder, .. } => decoder.0.is_hardware(),
            // Nomes dos motores com aceleração por GPU no alhazen.
            Fonte::Clipe { clip, .. } => matches!(
                clip.video_backend(),
                Some("vaapi" | "nvdec" | "mediacodec" | "videotoolbox" | "mf")
            ),
            #[cfg(test)]
            Fonte::Fake { .. } => false,
        }
    }

    /// Se esta fonte é o `Clip` (só em testes: prova a preferência).
    #[cfg(test)]
    fn usa_clipe(&self) -> bool {
        matches!(self.fonte, Fonte::Clipe { .. })
    }

    /// Cadência do clipe em quadros por segundo.
    pub fn fps(&self) -> f64 {
        self.fps
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    /// O quadro pintado agora.
    pub fn current(&self) -> Option<&Arc<RenderImage>> {
        self.atual.as_ref()
    }
}

/// O stream decodificando fora da thread da UI: cada tick só recolhe o
/// quadro que a thread de fundo já deixou pronto e, se ela estiver
/// livre, a manda avançar até o quadro devido pelo relógio. A UI nunca
/// espera o decode H.264 nem a conversão para RGBA.
pub struct CoverPlayer {
    url: String,
    fps: f64,
    started: Instant,
    stream: Arc<std::sync::Mutex<CoverStream>>,
    pronto: Arc<std::sync::Mutex<Option<Arc<RenderImage>>>>,
    ocupado: Arc<AtomicBool>,
    /// As durações de decode medidas na thread de fundo: ela recolhe do
    /// stream e empurra para cá (só `take` + `extend`, microssegundos) e
    /// a UI drena daqui — nunca espera um decode em curso.
    amostras: Arc<std::sync::Mutex<Vec<Duration>>>,
    atual: Option<Arc<RenderImage>>,
    governador: Governor,
    /// Quadros que saíram da tela mas seguem no atlas até o atraso
    /// cobrir a GPU; a shell solta cada lote via `take_retired`.
    aposento: FrameRetire,
    /// Lotes já liberados pelo atraso, à espera do `drop_image` na UI.
    prontos: Vec<Arc<RenderImage>>,
    /// O tipo do descodificador na construção (sem mutex na UI).
    hardware: bool,
}

impl CoverPlayer {
    pub fn new(stream: CoverStream, tier: usize) -> Self {
        let atual = stream.current().cloned();
        let hardware = stream.is_hardware();
        // Com hardware, a escada sempre começa no topo: o governador
        // desce sozinho se o ritmo não sustentar.
        let governador = Governor::new(if hardware { 0 } else { tier }, stream.fps());
        Self {
            url: stream.url().to_string(),
            fps: stream.fps(),
            started: stream.started_at(),
            stream: Arc::new(std::sync::Mutex::new(stream)),
            pronto: Arc::new(std::sync::Mutex::new(None)),
            ocupado: Arc::new(AtomicBool::new(false)),
            amostras: Arc::new(std::sync::Mutex::new(Vec::new())),
            atual,
            governador,
            aposento: FrameRetire::new(APOSENTO_ATRASO),
            prontos: Vec::new(),
            hardware,
        }
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn fps(&self) -> f64 {
        self.fps
    }

    pub fn started_at(&self) -> Instant {
        self.started
    }

    pub fn current(&self) -> Option<&Arc<RenderImage>> {
        self.atual.as_ref()
    }

    /// Recolhe o quadro pronto e dispara o avanço de fundo. Devolve se
    /// o quadro pintado mudou. O quadro anterior aposenta na fila (sai
    /// do atlas só via `take_retired`, com o atraso cobrindo a GPU).
    pub fn tick(&mut self) -> bool {
        let novo = self.pronto.lock().ok().and_then(|mut slot| slot.take());
        let mudou = novo.is_some();
        if let Some(novo) = novo
            && let Some(antigo) = self.atual.replace(novo)
        {
            self.prontos.extend(self.aposento.push(antigo));
            debug_assert!(self.aposento.len() <= APOSENTO_ATRASO);
        }
        if !self.ocupado.swap(true, Ordering::AcqRel) {
            let stream = Arc::clone(&self.stream);
            let pronto = Arc::clone(&self.pronto);
            let ocupado = Arc::clone(&self.ocupado);
            let amostras = Arc::clone(&self.amostras);
            let started = self.started;
            std::thread::spawn(move || {
                let novas = if let Ok(mut stream) = stream.lock() {
                    if stream.show_elapsed(started.elapsed()) {
                        if let (Some(img), Ok(mut slot)) =
                            (stream.current().cloned(), pronto.lock())
                        {
                            *slot = Some(img);
                        }
                    }
                    // Recolhe as amostras ainda sob o mutex do stream (só
                    // um `take`, microssegundos); a UI as drena da fila
                    // própria sem tocar neste mutex.
                    stream.take_decode_samples()
                } else {
                    Vec::new()
                };
                if let Ok(mut fila) = amostras.lock() {
                    fila.extend(novas);
                }
                ocupado.store(false, Ordering::Release);
            });
        }
        mudou
    }

    /// Alimenta o governador com as descodificações medidas na thread de
    /// fundo desde a última coleta e devolve a decisão resultante (`None`
    /// sem amostras novas; a mais grave do lote quando há várias). Drena
    /// só a fila própria — nunca o mutex do stream, que pode estar preso
    /// num decode de centenas de ms na thread de fundo.
    pub fn take_decision(&mut self) -> Option<Decision> {
        let amostras = self
            .amostras
            .lock()
            .map(|mut fila| std::mem::take(&mut *fila))
            .unwrap_or_default();
        // A mais grave do lote vence: um StepDown/GiveUp no meio das
        // amostras não pode ser engolido pelos Keeps seguintes (a
        // sequência lenta do governador já zerou ali).
        let mut decisao = None;
        for amostra in amostras {
            let atual = self.governador.observe(amostra);
            decisao = Some(match (decisao, atual) {
                (Some(Decision::GiveUp), _) | (_, Decision::GiveUp) => Decision::GiveUp,
                (Some(Decision::StepDown), _) | (_, Decision::StepDown) => Decision::StepDown,
                _ => atual,
            });
        }
        decisao
    }

    /// Quadros liberados pelo atraso desde a última coleta: a shell chama
    /// `cx.drop_image` em cada um, como no `take_np_fade`.
    pub fn take_retired(&mut self) -> Vec<Arc<RenderImage>> {
        std::mem::take(&mut self.prontos)
    }

    /// Tudo que ainda prende textura deste player (o atual, os prontos e
    /// a fila): a shell solta na troca de capa, sem vazar VRAM.
    pub fn aposentar_tudo(&mut self) -> Vec<Arc<RenderImage>> {
        let mut tudo = std::mem::take(&mut self.prontos);
        tudo.extend(self.aposento.drain_all());
        tudo.extend(self.atual.take());
        tudo
    }

    /// Se o stream sai do hardware (a escada do programa rebaixa e
    /// persiste o nível; o hardware sempre recomeça no topo).
    pub fn is_hardware(&self) -> bool {
        self.hardware
    }
}

/// Diz se os bytes são um MP4 ISO-BMFF (`ftyp` no lugar de sempre) e não
/// um Annex B cru: o loop do TIDAL baixa `…mp4`, que é o primeiro caso.
fn is_mp4(bytes: &[u8]) -> bool {
    bytes.len() >= 8 && bytes[4..8] == *b"ftyp"
}

/// Lê um inteiro sem sinal big-endian; fora do fim, `None`.
fn ler_u32(bytes: &[u8], pos: usize) -> Option<u32> {
    bytes
        .get(pos..pos + 4)
        .map(|janela| u32::from_be_bytes([janela[0], janela[1], janela[2], janela[3]]))
}

/// As caixas filhas de `bytes[inicio..fim]` como `(tipo, corpo)`: pula o
/// tamanho e, no `size == 1`, o tamanho largo de 64 bits.
fn caixas(bytes: &[u8], inicio: usize, fim: usize) -> Vec<([u8; 4], &[u8])> {
    let mut filhas = Vec::new();
    let mut pos = inicio;
    while pos + 8 <= fim.min(bytes.len()) {
        let mut tamanho = ler_u32(bytes, pos).unwrap_or(0) as usize;
        let mut cabeca = 8;
        if tamanho == 1 {
            let largo = bytes
                .get(pos + 8..pos + 16)
                .map(|janela| {
                    u64::from_be_bytes([
                        janela[0], janela[1], janela[2], janela[3], janela[4], janela[5],
                        janela[6], janela[7],
                    ])
                })
                .unwrap_or(0);
            tamanho = largo.min(usize::MAX as u64) as usize;
            cabeca = 16;
        }
        if tamanho < cabeca || pos + tamanho > fim.min(bytes.len()) {
            break;
        }
        let tipo: [u8; 4] = bytes[pos + 4..pos + 8].try_into().unwrap_or([0; 4]);
        filhas.push((tipo, &bytes[pos + cabeca..pos + tamanho]));
        if tamanho == 0 {
            break;
        }
        pos += tamanho;
    }
    filhas
}

/// O interior com caixas filhas de cada contêiner: o `stsd` carrega 8
/// bytes de preâmbulo antes das entradas; a entrada de amostra visual
/// (`avc1`/`avc3`) carrega 78 bytes fixos antes do `avcC`.
fn interior<'a>(tipo: &[u8; 4], corpo: &'a [u8]) -> Option<&'a [u8]> {
    match tipo {
        b"moov" | b"trak" | b"edts" | b"mdia" | b"minf" | b"dinf" | b"stbl" => Some(corpo),
        b"stsd" => corpo.get(8..),
        b"avc1" | b"avc3" => corpo.get(78..),
        _ => None,
    }
}

/// O `avcC` do trak de vídeo: os SPS/PPS do `moov` e o tamanho do
/// prefixo de cada NAL nas amostras.
fn avcc_do_moov(moov: &[u8]) -> Option<ParametrosAvcc> {
    for (tipo, trak) in caixas(moov, 0, moov.len()) {
        if &tipo != b"trak" {
            continue;
        }
        let mut video = false;
        let mut avcc: Option<&[u8]> = None;
        let mut pilha = vec![(tipo, trak)];
        while let Some((pai, corpo)) = pilha.pop() {
            let dentro = interior(&pai, corpo).unwrap_or(corpo);
            for (filho, neto) in caixas(dentro, 0, dentro.len()) {
                if &filho == b"hdlr" && neto.len() >= 12 && neto[8..12] == *b"vide" {
                    video = true;
                }
                if &filho == b"avcC" {
                    avcc = Some(neto);
                }
                if interior(&filho, neto).is_some() {
                    pilha.push((filho, neto));
                }
            }
        }
        let Some(avcc) = avcc.filter(|_| video) else {
            continue;
        };
        if avcc.len() < 7 || avcc[0] != 1 {
            continue;
        }
        let prefixo = (avcc[4] & 0x03) as usize + 1;
        let mut sps = Vec::new();
        let mut pps = Vec::new();
        let mut pos = 6;
        let quantos_sps = (avcc[5] & 0x1f) as usize;
        for _ in 0..quantos_sps {
            let tamanho = avcc
                .get(pos..pos + 2)
                .map(|j| u16::from_be_bytes([j[0], j[1]]))? as usize;
            pos += 2;
            sps.push(avcc.get(pos..pos + tamanho)?.to_vec());
            pos += tamanho;
        }
        let quantos_pps = *avcc.get(pos)? as usize;
        pos += 1;
        for _ in 0..quantos_pps {
            let tamanho = avcc
                .get(pos..pos + 2)
                .map(|j| u16::from_be_bytes([j[0], j[1]]))? as usize;
            pos += 2;
            pps.push(avcc.get(pos..pos + tamanho)?.to_vec());
            pos += tamanho;
        }
        if sps.is_empty() || pps.is_empty() {
            continue;
        }
        return Some((sps, pps, prefixo));
    }
    None
}

/// Os deslocamentos e tamanhos das amostras do trak de vídeo, na ordem
/// do arquivo (`stsc` + `stsz` + `stco`/`co64` do `stbl`).
fn amostras_do_moov(moov: &[u8]) -> Option<Vec<(usize, usize)>> {
    for (tipo, trak) in caixas(moov, 0, moov.len()) {
        if &tipo != b"trak" {
            continue;
        }
        let mut video = false;
        let mut tabelas: Option<(&[u8], &[u8], &[u8])> = None;
        let mut pilha = vec![(tipo, trak)];
        while let Some((pai, corpo)) = pilha.pop() {
            let dentro = interior(&pai, corpo).unwrap_or(corpo);
            let mut desta = (None, None, None);
            for (filho, neto) in caixas(dentro, 0, dentro.len()) {
                if &filho == b"hdlr" && neto.len() >= 12 && neto[8..12] == *b"vide" {
                    video = true;
                }
                match &filho {
                    b"stsc" => desta.0 = Some(neto),
                    b"stsz" => desta.1 = Some(neto),
                    b"stco" => {
                        if desta.2.is_none() {
                            desta.2 = Some(neto);
                        }
                    }
                    b"co64" => desta.2 = Some(neto),
                    _ => {}
                }
                if interior(&filho, neto).is_some() {
                    pilha.push((filho, neto));
                }
            }
            if tabelas.is_none()
                && let (Some(stsc), Some(stsz), Some(pontos)) = desta
            {
                tabelas = Some((stsc, stsz, pontos));
            }
        }
        if !video {
            continue;
        }
        let Some((stsc, stsz, pontos)) = tabelas else {
            continue;
        };
        let entradas = ler_u32(stsc, 4).unwrap_or(0) as usize;
        let mut por_chunk: Vec<(u32, u32)> = Vec::new();
        for i in 0..entradas {
            let base = 8 + i * 12;
            por_chunk.push((
                ler_u32(stsc, base).unwrap_or(1),
                ler_u32(stsc, base + 4).unwrap_or(0),
            ));
        }
        if por_chunk.is_empty() {
            continue;
        }
        let largo = pontos.len() >= 8 && {
            let entradas = ler_u32(pontos, 4).unwrap_or(0) as usize;
            pontos.len() >= 8 + entradas * 8
        };
        let chunks = ler_u32(pontos, 4).unwrap_or(0) as usize;
        let mut deslocamentos = Vec::with_capacity(chunks);
        for i in 0..chunks {
            let deslocamento = if largo {
                pontos
                    .get(8 + i * 8..8 + i * 8 + 8)
                    .map(|j| u64::from_be_bytes([j[0], j[1], j[2], j[3], j[4], j[5], j[6], j[7]]))
                    .unwrap_or(0)
            } else {
                ler_u32(pontos, 8 + i * 4).unwrap_or(0) as u64
            };
            deslocamentos.push(deslocamento);
        }
        let uniforme = ler_u32(stsz, 4).unwrap_or(0) as usize;
        let quantas = ler_u32(stsz, 8).unwrap_or(0) as usize;
        let mut tamanhos = Vec::with_capacity(quantas);
        if uniforme != 0 {
            tamanhos.resize(quantas, uniforme);
        } else {
            for i in 0..quantas {
                tamanhos.push(ler_u32(stsz, 12 + i * 4).unwrap_or(0) as usize);
            }
        }
        let mut amostras = Vec::new();
        let mut amostra = 0;
        for (chunk, deslocamento) in deslocamentos.iter().enumerate() {
            let numero = (chunk + 1) as u32;
            let mut por_este = 0;
            for (primeiro, quantos) in &por_chunk {
                if *primeiro <= numero {
                    por_este = *quantos;
                }
            }
            let mut pos = *deslocamento as usize;
            for _ in 0..por_este {
                let Some(tamanho) = tamanhos.get(amostra).copied() else {
                    break;
                };
                amostras.push((pos, tamanho));
                pos = pos.saturating_add(tamanho);
                amostra += 1;
            }
        }
        if amostras.is_empty() {
            continue;
        }
        return Some(amostras);
    }
    None
}

/// O fps real do mp4 do loop (timescale do `mdhd` sobre o primeiro
/// delta do `stts`, na trilha de vídeo): o passo do timer segue o
/// clipe, não um chute fixo. Fora do intervalo são (1–240), `None`.
fn fps_do_mp4(bytes: &[u8]) -> Option<f64> {
    let topo = caixas(bytes, 0, bytes.len());
    let moov = topo.iter().find(|(tipo, _)| tipo == b"moov")?.1;
    for (tipo, trak) in caixas(moov, 0, moov.len()) {
        if tipo != *b"trak" {
            continue;
        }
        let Some(mdia) = caixas(trak, 0, trak.len())
            .into_iter()
            .find(|(tipo, _)| tipo == b"mdia")
            .map(|(_, corpo)| corpo)
        else {
            continue;
        };
        let filhos_mdia = caixas(mdia, 0, mdia.len());
        let eh_video = filhos_mdia
            .iter()
            .find(|(tipo, _)| tipo == b"hdlr")
            .is_some_and(|(_, corpo)| corpo.get(8..12) == Some(b"vide"));
        if !eh_video {
            continue;
        }
        let Some(mdhd) = filhos_mdia
            .iter()
            .find(|(tipo, _)| tipo == b"mdhd")
            .map(|(_, corpo)| *corpo)
        else {
            continue;
        };
        let versao = mdhd.first().copied()?;
        let timescale = ler_u32(mdhd, if versao == 1 { 20 } else { 12 })?;
        let Some(minf) = filhos_mdia
            .iter()
            .find(|(tipo, _)| tipo == b"minf")
            .map(|(_, corpo)| *corpo)
        else {
            continue;
        };
        let Some(stbl) = caixas(minf, 0, minf.len())
            .into_iter()
            .find(|(tipo, _)| tipo == b"stbl")
            .map(|(_, corpo)| corpo)
        else {
            continue;
        };
        let Some(stts) = caixas(stbl, 0, stbl.len())
            .into_iter()
            .find(|(tipo, _)| tipo == b"stts")
            .map(|(_, corpo)| corpo)
        else {
            continue;
        };
        let delta = ler_u32(stts, 12)?;
        if timescale == 0 || delta == 0 {
            continue;
        }
        let fps = f64::from(timescale) / f64::from(delta);
        if (1.0..=240.0).contains(&fps) {
            return Some(fps);
        }
    }
    None
}

/// Demuxa o MP4 ISO-BMFF do loop para Annex B: SPS/PPS do `avcC` na
/// frente e cada NAL AVCC das amostras com o código de início e o
/// cabeçalho original. Sem `moov` de vídeo íntegro (ou fragmentado, com
/// `moof`), `None` — quem chama segue na fixa.
fn demux_mp4_para_annex_b(bytes: &[u8]) -> Option<Vec<u8>> {
    let topo = caixas(bytes, 0, bytes.len());
    if topo.iter().any(|(tipo, _)| tipo == b"moof") {
        return None;
    }
    let moov = topo.iter().find(|(tipo, _)| tipo == b"moov")?.1;
    let (sps, pps, prefixo) = avcc_do_moov(moov)?;
    let amostras = amostras_do_moov(moov)?;
    let mut saida = Vec::new();
    for parametros in sps.iter().chain(&pps) {
        saida.extend_from_slice(&[0, 0, 0, 1]);
        saida.extend_from_slice(parametros);
    }
    let mut viu_fatia = false;
    for (deslocamento, tamanho) in amostras {
        let fim = deslocamento.checked_add(tamanho)?;
        let amostra = bytes.get(deslocamento..fim)?;
        let mut pos = 0;
        while pos + prefixo <= amostra.len() {
            let mut tamanho_nal = 0usize;
            for i in 0..prefixo {
                tamanho_nal = (tamanho_nal << 8) | amostra[pos + i] as usize;
            }
            pos += prefixo;
            let nal = amostra.get(pos..pos + tamanho_nal)?;
            pos += tamanho_nal;
            if nal.is_empty() {
                continue;
            }
            viu_fatia = viu_fatia || (1..=5).contains(&(nal[0] & 0x1f));
            saida.extend_from_slice(&[0, 0, 0, 1]);
            saida.extend_from_slice(nal);
        }
    }
    if !viu_fatia {
        return None;
    }
    Some(saida)
}

/// Fatia o Annex B em NALs com o cabeçalho original intacto: cada item
/// é o NAL inteiro, do byte de cabeçalho ao fim, sem o código de início.
fn fatiar(fluxo: &[u8]) -> Vec<&[u8]> {
    let mut marcas: Vec<usize> = Vec::new();
    let mut at = 0;
    while at + 3 <= fluxo.len() {
        if fluxo[at] == 0 && fluxo[at + 1] == 0 && fluxo[at + 2] == 1 {
            marcas.push(at);
            at += 3;
        } else if at + 4 <= fluxo.len()
            && fluxo[at] == 0
            && fluxo[at + 1] == 0
            && fluxo[at + 2] == 0
            && fluxo[at + 3] == 1
        {
            marcas.push(at);
            at += 4;
        } else {
            at += 1;
        }
    }
    let mut nals = Vec::new();
    for (posicao, marca) in marcas.iter().enumerate() {
        let codigo = if fluxo[*marca + 2] == 1 { 3 } else { 4 };
        let comeco = marca + codigo;
        let fim = marcas.get(posicao + 1).copied().unwrap_or(fluxo.len());
        if comeco < fim {
            nals.push(&fluxo[comeco..fim]);
        }
    }
    nals
}

/// Agrupa o fluxo Annex B em access units (uma por fatia, com os códigos
/// de início como o `decode` do motor espera): cada NAL acumula até a
/// próxima fatia (tipos 1–5), que fecha a unidade. Sem fatia, vazio.
fn access_units_de_annex_b(fluxo: &[u8]) -> Vec<Vec<u8>> {
    let mut aus = Vec::new();
    let mut unidade: Vec<u8> = Vec::new();
    for nal in fatiar(fluxo) {
        let Some((cabeca, _)) = nal.split_first() else {
            continue;
        };
        unidade.extend_from_slice(&[0, 0, 0, 1]);
        unidade.extend_from_slice(nal);
        if (1..=5).contains(&(cabeca & 0x1f)) {
            aus.push(std::mem::take(&mut unidade));
        }
    }
    aus
}

/// As access units do loop: com ISO-BMFF (`ftyp`), demuxa antes; com Annex
/// B cru, agrupa direto. `None` sem `moov` de vídeo íntegro ou sem fatia —
/// quem chama segue na fixa.
fn access_units(bytes: &[u8]) -> Option<Vec<Vec<u8>>> {
    let aus = if is_mp4(bytes) {
        access_units_de_annex_b(&demux_mp4_para_annex_b(bytes)?)
    } else {
        access_units_de_annex_b(bytes)
    };
    (!aus.is_empty()).then_some(aus)
}

/// O quadro decodificado presta para virar imagem: tem dimensão e o
/// RGB íntegro (3 bytes por pixel).
fn frame_integro(frame: &Frame) -> bool {
    frame.width != 0
        && frame.height != 0
        && frame.rgb.len() == frame.width as usize * frame.height as usize * 3
}

/// RGB vira RGBA opaco (com R/B trocados, como o GPUI espera).
fn rgba_do_frame(frame: &Frame) -> image::RgbaImage {
    let mut rgba = image::RgbaImage::new(frame.width, frame.height);
    let (trios, _) = frame.rgb.as_chunks::<3>();
    for (pixel, rgb) in rgba.pixels_mut().zip(trios) {
        pixel.0 = [rgb[2], rgb[1], rgb[0], 255];
    }
    rgba
}

/// Guarda o RGBA no tamanho servido do quadrado da superfície: o
/// fullscreen guarda o nativo, sem downscale e sem teto de quadros; as
/// demais reduzem para [`LOOP_STORE_PX`]. Junto vêm os bytes residentes.
fn servido_para_surface(
    rgba: image::RgbaImage,
    surface: CoverSurface,
) -> (Arc<RenderImage>, usize) {
    let (largura, altura) = (rgba.width(), rgba.height());
    let (pronto, bytes) = match surface {
        CoverSurface::NowPlaying => {
            let bytes = largura as usize * altura as usize * 4;
            (rgba, bytes)
        }
        _ => {
            if largura <= LOOP_STORE_PX && altura <= LOOP_STORE_PX {
                let bytes = largura as usize * altura as usize * 4;
                (rgba, bytes)
            } else {
                let bytes = LOOP_STORE_PX as usize * LOOP_STORE_PX as usize * 4;
                (
                    image::imageops::resize(
                        &rgba,
                        LOOP_STORE_PX,
                        LOOP_STORE_PX,
                        image::imageops::FilterType::Triangle,
                    ),
                    bytes,
                )
            }
        }
    };
    (
        Arc::new(RenderImage::new(vec![image::Frame::new(pronto)])),
        bytes,
    )
}

/// Vira um quadro decodificado em imagem pronta para o `img`, no tamanho
/// servido (o do quadrado da superfície). O que não tem dimensão ou
/// tamanho íntegro cai fora (`None`); junto vêm os bytes RGBA residentes.
fn imagem_do_frame(frame: &Frame, surface: CoverSurface) -> Option<(Arc<RenderImage>, usize)> {
    if !frame_integro(frame) {
        return None;
    }
    Some(servido_para_surface(rgba_do_frame(frame), surface))
}

/// O quadro do `Clip` presta para virar imagem: tem dimensão e o BGRA
/// íntegro (4 bytes por pixel).
fn clip_integro(quadro: &ClipFrame) -> bool {
    quadro.width != 0
        && quadro.height != 0
        && quadro.bgra.len() == quadro.width as usize * quadro.height as usize * 4
}

/// Vira um quadro BGRA do `Clip` em imagem pronta para o `img`: BGR vira
/// RGB e o alfa sai sempre opaco (a capa não tem transparência). O
/// tamanho servido segue o da superfície, como no caminho próprio.
fn imagem_do_clip_frame(
    quadro: &ClipFrame,
    surface: CoverSurface,
) -> Option<(Arc<RenderImage>, usize)> {
    if !clip_integro(quadro) {
        return None;
    }
    let mut rgba = image::RgbaImage::new(quadro.width, quadro.height);
    let (quartetos, _) = quadro.bgra.as_chunks::<4>();
    for (pixel, bgra) in rgba.pixels_mut().zip(quartetos) {
        pixel.0 = [bgra[2], bgra[1], bgra[0], 255];
    }
    Some(servido_para_surface(rgba, surface))
}

#[cfg(test)]
mod tests {
    use super::*;

    const UUID: &str = "6878308-7758431-95eb42915fdd9c";

    #[test]
    fn desligada_ou_sem_uuid_e_so_a_fixa() {
        assert_eq!(loop_url(Some(UUID), false, 640), None);
        assert_eq!(loop_url(None, true, 640), None);
        assert_eq!(loop_url(Some(""), true, 640), None);
    }

    fn solid_frame(cor: [u8; 3]) -> Frame {
        Frame {
            width: 2,
            height: 2,
            rgb: vec![
                cor[0], cor[1], cor[2], cor[0], cor[1], cor[2], cor[0], cor[1], cor[2], cor[0],
                cor[1], cor[2],
            ],
        }
    }

    #[test]
    fn stream_agrupa_nals_por_access_unit() {
        // SPS + PPS + IDR fecham a AU 0; cada fatia seguinte é uma AU.
        let bytes = [
            [0u8, 0, 0, 1, 0x67, 0x42].as_slice(),
            [0, 0, 0, 1, 0x68, 0xce].as_slice(),
            [0, 0, 0, 1, 0x65, 0xaa].as_slice(),
            [0, 0, 0, 1, 0x61, 0xbb].as_slice(),
            [0, 0, 1, 0x65, 0xcc].as_slice(),
        ]
        .concat();
        let aus = access_units(&bytes).expect("fatia rende AU");
        assert_eq!(aus.len(), 3);
        // Cada AU alimenta o `decode` com códigos de início (o de 3
        // bytes vira 4, ambos valem em Annex B).
        assert!(aus[0].starts_with(&[0, 0, 0, 1, 0x67]));
        assert!(aus[2].starts_with(&[0, 0, 0, 1, 0x65]));
        // Sem fatia não há stream: quem chama segue na fixa.
        let so_params = [[0u8, 0, 0, 1, 0x67, 0x42].as_slice()].concat();
        assert!(access_units(&so_params).is_none());
        assert!(access_units(b"lixo sem start code").is_none());
    }

    #[test]
    fn fonte_e_por_superficie_sem_loop_na_barra() {
        use super::CoverSurface;
        use super::surface_uuid;
        // Detail: só o clipe do álbum aberto (nunca o da faixa atual).
        assert_eq!(
            surface_uuid(CoverSurface::Detail, Some("detail"), Some("player")),
            Some("detail")
        );
        assert_eq!(
            surface_uuid(CoverSurface::Detail, None, Some("player")),
            None
        );
        // Now-playing: só o clipe da faixa atual.
        assert_eq!(
            surface_uuid(CoverSurface::NowPlaying, Some("detail"), Some("player")),
            Some("player")
        );
        assert_eq!(
            surface_uuid(CoverSurface::NowPlaying, Some("detail"), None),
            None
        );
        // Barra/pill: capa fixa por ora — nenhum loop, dos dois lados.
        assert_eq!(
            surface_uuid(CoverSurface::Player, Some("detail"), Some("player")),
            None
        );
        // Uuid vazio conta como ausente.
        assert_eq!(
            surface_uuid(CoverSurface::Detail, Some(""), Some("player")),
            None
        );
        assert_eq!(surface_uuid(CoverSurface::NowPlaying, None, Some("")), None);
    }

    #[test]
    fn cadencia_usa_o_fps_do_clipe_com_fallback_30() {
        use std::time::Duration;
        assert_eq!(effective_fps(24.0), 24.0);
        assert_eq!(effective_fps(30.0), 30.0);
        assert_eq!(effective_fps(0.0), LOOP_FPS);
        assert_eq!(effective_fps(f64::NAN), LOOP_FPS);
        assert_eq!(effective_fps(241.0), LOOP_FPS);

        // Índice pelo relógio: 30fps => quadro 30 em 1s, volta com 300.
        assert_eq!(frame_index_at(Duration::ZERO, 30.0, 300), 0);
        assert_eq!(frame_index_at(Duration::from_millis(500), 30.0, 300), 15);
        assert_eq!(frame_index_at(Duration::from_secs(1), 30.0, 300), 30);
        assert_eq!(frame_index_at(Duration::from_secs(10), 30.0, 300), 0);
        // Fps inválido cai para 30; tira vazia fica em 0.
        assert_eq!(frame_index_at(Duration::from_secs(1), f64::NAN, 300), 30);
        assert_eq!(frame_index_at(Duration::from_secs(1), 30.0, 0), 0);

        // show_elapsed dirige o cursor pela cadência do clipe (10fps aqui).
        let cancel = Arc::new(AtomicBool::new(false));
        let gerados = Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut stream = fita_fake(3, 10.0, Arc::clone(&cancel), Arc::clone(&gerados));
        assert_eq!(stream.pos(), 0);
        stream.show_elapsed(Duration::from_millis(100));
        assert_eq!(stream.pos(), 1);
        stream.show_elapsed(Duration::from_millis(250));
        assert_eq!(stream.pos(), 2);
        stream.show_elapsed(Duration::from_millis(300));
        assert_eq!(stream.pos(), 0);
    }

    #[test]
    fn tamanho_servido_corresponde_ao_quadrado_da_superficie() {
        use super::CoverSurface;
        use super::surface_pixels;
        // Detail pinta a capa em 224px: o menor servido que cobre é 320.
        assert_eq!(surface_pixels(CoverSurface::Detail, 52), 224);
        assert_eq!(
            talune_model::video_cover_size(surface_pixels(CoverSurface::Detail, 52)),
            320
        );
        // Now-playing fullscreen: pede o teto (1280), sem downscale.
        assert_eq!(surface_pixels(CoverSurface::NowPlaying, 52), 1280);
        assert_eq!(
            talune_model::video_cover_size(surface_pixels(CoverSurface::NowPlaying, 52)),
            1280
        );
        // Barra/pill pintam a miniatura (52px): servido 80, sem baixar 640.
        assert_eq!(surface_pixels(CoverSurface::Player, 52), 52);
        assert_eq!(
            talune_model::video_cover_size(surface_pixels(CoverSurface::Player, 52)),
            80
        );
    }

    #[test]
    fn size_da_url_le_o_servido_da_url() {
        assert_eq!(
            super::size_da_url("https://resources.tidal.com/videos/aa/bb/cc/640x640.mp4"),
            640
        );
        assert_eq!(
            super::size_da_url("https://resources.tidal.com/videos/aa/bb/cc/1280x1280.mp4"),
            1280
        );
        // Fora do padrão, o teto: a chave nunca quebra.
        assert_eq!(
            super::size_da_url("https://x/y.mp4"),
            super::NOW_PLAYING_COVER_PX
        );
        assert_eq!(super::size_da_url("sem-barra"), super::NOW_PLAYING_COVER_PX);
    }

    #[test]
    fn loop_url_now_playing_pede_maximo() {
        // O fullscreen pede o teto (1280): nada de 320 no mp4 do now-playing.
        let pixels = surface_pixels(CoverSurface::NowPlaying, 52);
        assert_eq!(talune_model::video_cover_size(pixels), 1280);
        let url = talune_model::video_cover_url(UUID, talune_model::video_cover_size(pixels));
        assert!(url.ends_with("1280x1280.mp4"), "{url}");
        // Detail e barra seguem nos tamanhos de sempre.
        assert_eq!(
            talune_model::video_cover_size(surface_pixels(CoverSurface::Detail, 52)),
            320
        );
        assert_eq!(
            talune_model::video_cover_size(surface_pixels(CoverSurface::Player, 52)),
            80
        );
    }

    #[test]
    fn imagem_do_frame_por_superficie_sem_teto_de_quadros() {
        // O ruim cai fora (sem dimensão ou RGB curto).
        assert!(
            imagem_do_frame(
                &Frame {
                    width: 0,
                    height: 0,
                    rgb: Vec::new(),
                },
                CoverSurface::Detail
            )
            .is_none()
        );
        assert!(
            imagem_do_frame(
                &Frame {
                    width: 2,
                    height: 2,
                    rgb: vec![0; 5],
                },
                CoverSurface::Detail
            )
            .is_none()
        );
        // Detail: o que passa de 320 desce para o teto; o pequeno não dá upscale.
        let (pequena, _) =
            imagem_do_frame(&solid_frame([10, 20, 30]), CoverSurface::Detail).unwrap();
        assert_eq!(pequena.size(0).width.0, 2);
        let grande = Frame {
            width: 640,
            height: 640,
            rgb: vec![7u8; 640 * 640 * 3],
        };
        let (reduzida, bytes) = imagem_do_frame(&grande, CoverSurface::Detail).unwrap();
        assert_eq!(reduzida.size(0).width.0, LOOP_STORE_PX as i32);
        assert_eq!(bytes, 320 * 320 * 4);
        // Fullscreen: nativo preservado, sem corte de quadros.
        let (nativa, bytes) = imagem_do_frame(&grande, CoverSurface::NowPlaying).unwrap();
        assert_eq!(nativa.size(0).width.0, 640);
        assert_eq!(nativa.frame_count(), 1);
        assert_eq!(bytes, 640 * 640 * 4);
    }

    // ---- P23: o loop em streaming (vídeo completo, RAM limitada) ----

    /// O quadro i da fita fake: 2x2 sólido com o índice nos canais.
    fn quadro_fake(i: usize) -> Frame {
        let r = (i % 256) as u8;
        let g = ((i / 256) % 256) as u8;
        solid_frame([r, g, 0])
    }

    /// Uma fita fake de `total` quadros que anota cada índice gerado.
    fn fita_fake(
        total: usize,
        fps: f64,
        cancel: Arc<AtomicBool>,
        gerados: Arc<std::sync::Mutex<Vec<usize>>>,
    ) -> CoverStream {
        CoverStream::fake(
            "stream-fake".to_string(),
            fps,
            total,
            CoverSurface::Detail,
            cancel,
            Box::new(move |i| {
                gerados.lock().unwrap().push(i);
                quadro_fake(i)
            }),
        )
    }

    /// Uma fita fake de `total` quadros em 1280² (o tamanho do fullscreen),
    /// gerados sob demanda sem pré-carregar nada.
    fn fita_grande(
        total: usize,
        fps: f64,
        cancel: Arc<AtomicBool>,
        gerados: Arc<std::sync::Mutex<Vec<usize>>>,
    ) -> CoverStream {
        CoverStream::fake(
            "stream-fake-1280".to_string(),
            fps,
            total,
            CoverSurface::NowPlaying,
            cancel,
            Box::new(move |i| {
                gerados.lock().unwrap().push(i);
                Frame {
                    width: 1280,
                    height: 1280,
                    rgb: vec![(i % 256) as u8; 1280 * 1280 * 3],
                }
            }),
        )
    }

    #[test]
    fn stream_fake_entrega_600_quadros_no_orcamento() {
        // 600 quadros a 60fps (10s): a fita inteira aparece, sem o teto
        // antigo de 330 e sem o corte de 256MB do fullscreen.
        let cancel = Arc::new(AtomicBool::new(false));
        let gerados = Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut stream = fita_fake(600, 60.0, Arc::clone(&cancel), Arc::clone(&gerados));
        assert_eq!(stream.total(), 600);
        for esperado in 0..599 {
            assert!(
                stream.next_frame().is_some(),
                "quadro {esperado} some no meio"
            );
            assert!(
                stream.quadros_residentes() <= STREAM_AHEAD,
                "buffer estourou no quadro {esperado}"
            );
            assert!(
                stream.bytes_estimados() <= STREAM_BYTES,
                "orçamento estourou no quadro {esperado}"
            );
        }
        assert_eq!(stream.pos(), 599);
        assert_eq!(*gerados.lock().unwrap(), (0..600).collect::<Vec<_>>());
    }

    #[test]
    fn stream_quadros_1280_no_orcamento() {
        // 600 quadros em 1280² (o caso que a tira antiga cortava em ~41):
        // o stream passa 1s de vídeo com 1 residente e dentro de STREAM_BYTES.
        let cancel = Arc::new(AtomicBool::new(false));
        let gerados = Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut stream = fita_grande(600, 60.0, Arc::clone(&cancel), Arc::clone(&gerados));
        assert_eq!(stream.total(), 600);
        for esperado in 0..60 {
            assert!(
                stream.next_frame().is_some(),
                "quadro {esperado} some no meio"
            );
            assert_eq!(stream.quadros_residentes(), 1);
            assert!(
                stream.bytes_estimados() <= STREAM_BYTES,
                "orçamento estourou no quadro {esperado}"
            );
        }
        // Nativo preservado no fullscreen: 1280 de lado, ~6,25 MB.
        assert_eq!(stream.current().unwrap().size(0).width.0, 1280);
        assert_eq!(stream.bytes_estimados(), 1280 * 1280 * 4);
    }

    #[test]
    fn stream_wrap_recomeca_do_zero() {
        let cancel = Arc::new(AtomicBool::new(false));
        let gerados = Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut stream = fita_fake(600, 60.0, Arc::clone(&cancel), Arc::clone(&gerados));
        for _ in 0..599 {
            assert!(stream.next_frame().is_some());
        }
        assert_eq!(stream.pos(), 599);
        // Fim da fita: o próximo é o quadro 0 de novo (reset no IDR).
        assert!(stream.next_frame().is_some());
        assert_eq!(stream.pos(), 0);
        assert_eq!(*gerados.lock().unwrap().last().unwrap(), 0);
    }

    #[test]
    fn stream_cancelamento_no_meio_devolve_vazio() {
        let cancel = Arc::new(AtomicBool::new(false));
        let gerados = Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut stream = fita_fake(600, 60.0, Arc::clone(&cancel), Arc::clone(&gerados));
        for _ in 0..10 {
            assert!(stream.next_frame().is_some());
        }
        cancel.store(true, Ordering::Relaxed);
        assert!(stream.next_frame().is_none());
        assert!(!stream.show_elapsed(std::time::Duration::from_secs(1)));
    }

    #[test]
    fn stream_fps_nativo_preservado() {
        let cancel = Arc::new(AtomicBool::new(false));
        let gerados = Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut stream = fita_fake(600, 60.0, Arc::clone(&cancel), Arc::clone(&gerados));
        assert_eq!(stream.fps(), 60.0);
        // 1s a 60fps sobre 600 quadros: o relógio pede o índice 60, e a
        // recuperação limitada chega lá em chamadas seguidas.
        for _ in 0..20 {
            stream.show_elapsed(std::time::Duration::from_secs(1));
        }
        assert_eq!(stream.pos(), 60);
        // Voltar no relógio dá a volta na fita (mesma semântica do
        // `frame_index_at`), também convergindo aos poucos: de 60 até 30
        // pela frente são 570 quadros.
        for _ in 0..200 {
            stream.show_elapsed(std::time::Duration::from_millis(500));
        }
        assert_eq!(stream.pos(), 30);
    }

    #[test]
    fn show_elapsed_decodifica_no_maximo_o_teto_por_tick() {
        // A recuperação de atraso nunca congela a UI: mesmo 10 s atrás
        // (300 quadros devidos), um tick gera no máximo o teto.
        let cancel = Arc::new(AtomicBool::new(false));
        let gerados = Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut stream = fita_fake(600, 30.0, Arc::clone(&cancel), Arc::clone(&gerados));
        gerados.lock().unwrap().clear(); // tira o quadro 0 da abertura
        assert!(stream.show_elapsed(std::time::Duration::from_secs(10)));
        assert_eq!(gerados.lock().unwrap().len(), CATCH_UP_FRAMES);
        assert_eq!(stream.pos(), CATCH_UP_FRAMES);
    }

    #[test]
    fn stream_bytes_ruins_ou_cancelados_viram_none() {
        // Qualquer falha pede a capa fixa: bytes sem fatia e carga
        // cancelada no meio viram `None`.
        assert!(
            CoverStream::from_bytes(
                "url",
                b"nem mp4 nem annex b",
                Arc::new(AtomicBool::new(false)),
                CoverSurface::Detail
            )
            .is_none()
        );
        let cancelado = Arc::new(AtomicBool::new(true));
        assert!(
            CoverStream::from_bytes("url", b"qualquer coisa", cancelado, CoverSurface::Detail)
                .is_none()
        );
    }

    #[test]
    fn player_reports_stepdown_when_decode_is_slow() {
        use crate::video_quality::Decision;
        // Fonte lenta: 80 ms por quadro a 30 fps (orçamento de ~33 ms).
        let cancel = Arc::new(AtomicBool::new(false));
        let stream = CoverStream::fake(
            "lento".to_string(),
            30.0,
            600,
            CoverSurface::NowPlaying,
            Arc::clone(&cancel),
            Box::new(move |i| {
                std::thread::sleep(Duration::from_millis(80));
                quadro_fake(i)
            }),
        );
        let mut player = CoverPlayer::new(stream, 0);
        let inicio = Instant::now();
        loop {
            player.tick();
            if player.take_decision() == Some(Decision::StepDown) {
                break;
            }
            assert!(
                inicio.elapsed() < Duration::from_secs(5),
                "sem StepDown em 5 s de descodificação lenta"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn take_decision_nao_bloqueia_com_o_stream_ocupado() {
        // A UI nunca espera o decode: com o mutex do stream ocupado por
        // 500 ms noutra thread (um `show_elapsed` lento na thread de
        // fundo), `take_decision` tem de voltar em menos de 50 ms.
        let cancel = Arc::new(AtomicBool::new(false));
        let gerados = Arc::new(std::sync::Mutex::new(Vec::new()));
        let stream = fita_fake(600, 30.0, Arc::clone(&cancel), Arc::clone(&gerados));
        let mut player = CoverPlayer::new(stream, 0);
        let stream = Arc::clone(&player.stream);
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _guard = stream.lock().unwrap();
            tx.send(()).unwrap();
            std::thread::sleep(Duration::from_millis(500));
        });
        rx.recv().unwrap();
        let t0 = Instant::now();
        let _ = player.take_decision();
        assert!(
            t0.elapsed() < Duration::from_millis(50),
            "take_decision bloqueou no mutex do stream: {:?}",
            t0.elapsed()
        );
    }

    #[test]
    fn player_keeps_when_fast() {
        use crate::video_quality::Decision;
        let cancel = Arc::new(AtomicBool::new(false));
        let gerados = Arc::new(std::sync::Mutex::new(Vec::new()));
        let stream = fita_fake(600, 30.0, Arc::clone(&cancel), Arc::clone(&gerados));
        let mut player = CoverPlayer::new(stream, 0);
        let inicio = Instant::now();
        while inicio.elapsed() < Duration::from_millis(500) {
            player.tick();
            let decisao = player.take_decision();
            assert!(
                decisao != Some(Decision::StepDown) && decisao != Some(Decision::GiveUp),
                "descodificação rápida não rebaixa: {decisao:?}"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    // ---- F15: a capa animada sobre o `Clip`, com o decode próprio de reserva ----

    /// A fixture H.264+AAC da crate do clipe (3 s, 640x360 a 30 fps).
    fn fixture_clipe() -> Vec<u8> {
        let caminho = format!(
            "{}/../clip/tests/fixtures/clip-640.mp4",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::read(&caminho).expect("lê a fixture do clipe")
    }

    #[test]
    fn clipe_bgra_vira_rgba_sem_trocar_cores() {
        let quadro = ClipFrame {
            width: 2,
            height: 1,
            bgra: Arc::from([10u8, 20, 30, 0, 40, 50, 60, 255]),
            pts: Duration::ZERO,
        };
        let (imagem, bytes) = imagem_do_clip_frame(&quadro, CoverSurface::Detail)
            .expect("quadro íntegro vira imagem");
        // BGR -> RGB, alfa sempre opaco (a capa não tem transparência).
        assert_eq!(
            imagem.as_bytes(0).expect("bytes do quadro"),
            &[30, 20, 10, 255, 60, 50, 40, 255]
        );
        assert_eq!(bytes, 8); // 2x1 RGBA
        // O ruim cai fora, como no caminho próprio.
        let vazio = ClipFrame {
            width: 0,
            height: 0,
            bgra: Arc::from([]),
            pts: Duration::ZERO,
        };
        assert!(imagem_do_clip_frame(&vazio, CoverSurface::Detail).is_none());
        let curto = ClipFrame {
            width: 2,
            height: 1,
            bgra: Arc::from([1u8, 2, 3]),
            pts: Duration::ZERO,
        };
        assert!(imagem_do_clip_frame(&curto, CoverSurface::Detail).is_none());
        // O tamanho servido segue o da superfície: o grande desce para
        // 320 no detail e sai nativo no fullscreen.
        let grande = ClipFrame {
            width: 640,
            height: 640,
            bgra: Arc::from(vec![7u8; 640 * 640 * 4]),
            pts: Duration::ZERO,
        };
        let (reduzida, bytes) =
            imagem_do_clip_frame(&grande, CoverSurface::Detail).expect("reduz no detail");
        assert_eq!(reduzida.size(0).width.0, LOOP_STORE_PX as i32);
        assert_eq!(bytes, 320 * 320 * 4);
        let (nativa, _) =
            imagem_do_clip_frame(&grande, CoverSurface::NowPlaying).expect("nativo no fullscreen");
        assert_eq!(nativa.size(0).width.0, 640);
    }

    #[test]
    fn tenta_clipe_recusa_lixo() {
        // Lixo não abre loop: quem chama cai na reserva (que também
        // recusa, e o `from_bytes` composto devolve `None` — ver
        // `stream_bytes_ruins_ou_cancelados_viram_none`).
        assert!(
            CoverStream::tenta_clipe(
                "url",
                b"nem mp4 nem annex b",
                None,
                Arc::new(AtomicBool::new(false)),
                CoverSurface::Detail,
            )
            .is_none()
        );
    }

    #[test]
    fn legado_sem_clipe_rejeita_lixo() {
        // A reserva segue recusando o que não presta, com ou sem `cancel`.
        assert!(
            CoverStream::from_bytes_legado(
                "url",
                b"nem mp4 nem annex b",
                Arc::new(AtomicBool::new(false)),
                CoverSurface::Detail,
            )
            .is_none()
        );
        assert!(
            CoverStream::from_bytes_legado(
                "url",
                b"qualquer coisa",
                Arc::new(AtomicBool::new(true)),
                CoverSurface::Detail,
            )
            .is_none()
        );
    }

    #[test]
    fn from_bytes_prefere_o_clipe() {
        // O mp4 íntegro abre no `Clip` (não na reserva) e os quadros
        // andam em ritmo real: 3 s a 30 fps dão 90 quadros na volta.
        let bytes = fixture_clipe();
        let mut stream = CoverStream::from_bytes(
            "fixture-clipe",
            &bytes,
            Arc::new(AtomicBool::new(false)),
            CoverSurface::Detail,
        )
        .expect("a fixture abre em stream");
        assert!(stream.usa_clipe(), "o Clip é a preferência");
        assert_eq!(stream.fps(), 30.0);
        assert_eq!(stream.total(), 90);
        let inicio = Instant::now();
        let mut quadros = 1u32;
        while quadros < 3 {
            if stream.next_frame().is_some() {
                quadros += 1;
            } else {
                assert!(
                    inicio.elapsed() < Duration::from_secs(15),
                    "só {quadros} quadros do Clip em 15 s"
                );
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }

    #[test]
    fn from_bytes_com_arquivo_abre_do_cache() {
        // O caminho do mp4 já guardado evita o encenado: o stream sai do
        // arquivo, com os mesmos bytes de reserva.
        let caminho = format!(
            "{}/../clip/tests/fixtures/clip-640.mp4",
            env!("CARGO_MANIFEST_DIR")
        );
        let bytes = std::fs::read(&caminho).expect("lê a fixture do clipe");
        let stream = CoverStream::from_bytes_com_arquivo(
            "fixture-clipe",
            &bytes,
            std::path::Path::new(&caminho),
            Arc::new(AtomicBool::new(false)),
            CoverSurface::Detail,
        )
        .expect("a fixture abre do arquivo");
        assert!(stream.usa_clipe(), "o Clip abre do arquivo do cache");
    }
}
