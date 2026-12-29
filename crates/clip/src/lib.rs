//! Clipes e vídeos longos do Talune: fachada fina sobre o `alhazen-core`.
//!
//! O [`Clip`] abre uma fonte (arquivo, HTTP ou HLS), entrega quadros BGRA
//! por [`Clip::poll_frame`] e empurra o áudio decodificado para uma saída do
//! nosso `audio-out` (ver `AUDIO.md`). Sem saída de áudio, o clipe toca mudo:
//! a bomba interna segue puxando o PCM em ritmo real, que é o que move o
//! relógio do vídeo.
//!
//! `Clip::open` sonda a mídia na thread de quem chama; o app deve chamá-lo
//! fora da thread da UI (é o que o `Player` do core recomenda).

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use alhazen_core::audio::{AudioOutputConfig, NullOutput};
use alhazen_core::decode::YuvFrame;
use alhazen_core::{Player, PlayerConfig, PlayerEvent, PlayerState, Source, VideoFrame};
use audio_out::{Output, PcmBuffer, PcmFormat, StreamParams};
use crossbeam_channel::Receiver;

/// Formato do PCM que o `Clip` pede ao motor: 48 kHz estéreo, o chão comum
/// das placas. O fio de áudio do core remixa e reamostra para ele.
const TAXA_PCM: u32 = 48_000;
const CANAIS_PCM: u16 = 2;

/// Cada puxada da bomba leva 10 ms de áudio (480 frames a 48 kHz).
const PUXADA_FRAMES: usize = 480;

/// Quadro pronto para mostrar: BGRA justo, `width * 4` bytes por linha.
#[derive(Clone, Debug)]
pub struct ClipFrame {
    /// Largura em pixels.
    pub width: u32,
    /// Altura em pixels.
    pub height: u32,
    /// Pixels BGRA, 4 bytes por pixel, sem passada extra.
    pub bgra: Arc<[u8]>,
    /// Momento de apresentação na mídia.
    pub pts: Duration,
}

/// Eventos do clipe para quem mostra.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClipEvent {
    /// A reprodução chegou ao fim da mídia.
    Ended,
    /// Falha fatal, com um diagnóstico curto.
    Error(String),
}

/// Erro de abertura do clipe.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ClipError {
    /// A fonte não é caminho nem URL válido.
    #[error("fonte inválida: {0}")]
    Fonte(String),
    /// O motor não conseguiu abrir a fonte.
    #[error("falha ao abrir: {0}")]
    Abertura(String),
}

/// Identidade do último quadro entregue: o `Player` repete o quadro atual
/// até o próximo vencer, e o `poll_frame` só entrega o novo. A comparação é
/// por ponteiro do `Arc`, então um seek para trás (que decodifica de novo o
/// mesmo `pts`) entrega o quadro mesmo assim.
#[derive(Clone)]
enum Entregue {
    Bgra(Arc<[u8]>),
    Yuv(Arc<YuvFrame>),
}

/// Converte f32 intercalado (-1.0..=1.0) para S16LE intercalado.
fn para_s16le(amostras: &[f32], fora: &mut Vec<u8>) {
    fora.clear();
    fora.reserve(amostras.len() * 2);
    for &a in amostras {
        let v = (a.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        fora.extend_from_slice(&v.to_le_bytes());
    }
}

/// Corpo da bomba de áudio (roda na thread dela).
fn girar_bomba(
    parar: &AtomicBool,
    nulo: &NullOutput,
    saida: &mut Option<Box<dyn Output>>,
    erro: &Mutex<Option<String>>,
) {
    fn anota(erro: &Mutex<Option<String>>, e: impl ToString) {
        *erro.lock().expect("mutex do erro da bomba envenenado") = Some(e.to_string());
    }
    let params = StreamParams::new(TAXA_PCM, CANAIS_PCM, PcmFormat::S16Le);
    if let Some(s) = saida {
        // Sem dispositivo, o vídeo segue mudo em vez de falhar o clipe.
        if let Err(e) = s.start(&params) {
            anota(erro, e);
            *saida = None;
        }
    }
    let passo = Duration::from_millis(10);
    let mut bytes = Vec::new();
    while !parar.load(Ordering::Relaxed) {
        let volta = Instant::now();
        let amostras = nulo.pull(PUXADA_FRAMES);
        if let Some(s) = saida {
            para_s16le(&amostras, &mut bytes);
            let bloco = PcmBuffer {
                params,
                bytes: std::mem::take(&mut bytes),
            };
            if let Err(e) = s.write(&bloco) {
                anota(erro, e);
                *saida = None;
            }
        }
        // Ritmo real: o relógio de áudio conta o puxado como ouvido na hora,
        // então puxar sem pausa adiantaria o vídeo além do som. Pausado, o
        // `pull` devolve silêncio sem consumir nada (o relógio congela).
        std::thread::sleep(passo.saturating_sub(volta.elapsed()));
    }
}

/// A bomba de áudio e seu desligamento: o `Drop` pede a parada e espera a
/// thread (no máximo uma puxada de 10 ms), sem prender a UI.
struct Bomba {
    parar: Arc<AtomicBool>,
    fio: Option<JoinHandle<()>>,
    erro: Arc<Mutex<Option<String>>>,
}

impl Bomba {
    fn liga(nulo: Arc<NullOutput>, mut saida: Option<Box<dyn Output>>) -> Self {
        let parar = Arc::new(AtomicBool::new(false));
        let erro = Arc::new(Mutex::new(None));
        let fio = std::thread::Builder::new()
            .name("clip-audio".into())
            .spawn({
                let parar = Arc::clone(&parar);
                let erro = Arc::clone(&erro);
                move || girar_bomba(&parar, &nulo, &mut saida, &erro)
            })
            .expect("cria a thread da bomba de áudio");
        Self {
            parar,
            fio: Some(fio),
            erro,
        }
    }

    fn erro(&self) -> MutexGuard<'_, Option<String>> {
        self.erro.lock().expect("mutex do erro da bomba envenenado")
    }
}

impl Drop for Bomba {
    fn drop(&mut self) {
        self.parar.store(true, Ordering::Relaxed);
        if let Some(fio) = self.fio.take() {
            let _ = fio.join();
        }
    }
}

/// Um clipe aberto: vídeo por `poll_frame`, eventos por `poll_event`, áudio
/// pela bomba interna rumo ao `audio-out`. No modo loop ([`Clip::open_loop`])
/// não há bomba nem áudio: o vídeo anda no relógio do sistema e o fim
/// recomeça por dentro, sem emitir `Ended`.
pub struct Clip {
    player: Player,
    eventos: Receiver<PlayerEvent>,
    pendentes: VecDeque<ClipEvent>,
    ultimo: Option<Entregue>,
    bomba: Option<Bomba>,
    laco: bool,
}

impl std::fmt::Debug for Clip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Clip")
            .field("estado", &self.player.state())
            .field("posicao", &self.player.position())
            .field("duracao", &self.player.duration())
            .finish_non_exhaustive()
    }
}

impl Clip {
    /// Abre a fonte em silêncio (a bomba puxa e descarta o PCM, movendo o
    /// vídeo). Para ouvir, use [`Clip::open_com_saida`].
    pub fn open(fonte: &str) -> Result<Self, ClipError> {
        Self::abrir(fonte, None)
    }

    /// Abre a fonte com o áudio indo para esta saída do `audio-out`
    /// (48 kHz estéreo S16LE). Se a saída falhar, o clipe segue mudo e o
    /// motivo fica em [`Clip::audio_error`].
    pub fn open_com_saida(fonte: &str, saida: Box<dyn Output>) -> Result<Self, ClipError> {
        Self::abrir(fonte, Some(saida))
    }

    fn abrir(fonte: &str, saida: Option<Box<dyn Output>>) -> Result<Self, ClipError> {
        let fonte = Source::parse(fonte).map_err(|e| ClipError::Fonte(e.to_string()))?;
        // `Null`: o PCM decodificado sai pelo `pull` da bomba, sem cpal
        // (o `audio-output` do core conflita com o nosso `audio-out`).
        let nulo = NullOutput::new(TAXA_PCM, CANAIS_PCM);
        let config = PlayerConfig {
            audio_output: AudioOutputConfig::Null(Arc::clone(&nulo)),
            ..PlayerConfig::default()
        };
        let player = Player::open(fonte, config).map_err(|e| ClipError::Abertura(e.to_string()))?;
        let eventos = player.events();
        let bomba = Bomba::liga(nulo, saida);
        Ok(Self {
            player,
            eventos,
            pendentes: VecDeque::new(),
            ultimo: None,
            bomba: Some(bomba),
            laco: false,
        })
    }

    /// Abre a fonte em loop mudo para a capa animada: sem saída de áudio
    /// e sem bomba (o áudio é ignorado e o vídeo anda no relógio do
    /// sistema). O fim recomeça sozinho — `seek` ao zero com a fila
    /// esvaziada, sem acumular memória — e nunca emite [`ClipEvent::Ended`].
    /// Já sai tocando; fonte não rebobinável emite `Ended` uma vez.
    pub fn open_loop(fonte: &str) -> Result<Self, ClipError> {
        let fonte = Source::parse(fonte).map_err(|e| ClipError::Fonte(e.to_string()))?;
        // `Disabled`: ignora as trilhas de áudio por completo (sem fio de
        // áudio, sem fila de PCM) e o vídeo segue o relógio do sistema.
        // Filas no padrão do motor: as rasas experimentadas (2 quadros,
        // 8 pacotes) só deslocaram o aquecimento sem abaixar o teto.
        let config = PlayerConfig {
            audio_output: AudioOutputConfig::Disabled,
            ..PlayerConfig::default()
        };
        let player = Player::open(fonte, config).map_err(|e| ClipError::Abertura(e.to_string()))?;
        let eventos = player.events();
        let clip = Self {
            player,
            eventos,
            pendentes: VecDeque::new(),
            ultimo: None,
            bomba: None,
            laco: true,
        };
        clip.play();
        Ok(clip)
    }

    /// Esvazia a fila do motor para `pendentes`; no modo loop, o fim
    /// recomeça por dentro em vez de virar evento.
    fn drenar(&mut self) {
        for ev in self.eventos.try_iter() {
            match ev {
                // `StateChanged(Ended)` sempre acompanha este; só um vira evento.
                PlayerEvent::Ended if self.laco && self.player.is_seekable() => {
                    self.player.seek(Duration::ZERO);
                    self.player.play();
                }
                PlayerEvent::Ended => self.pendentes.push_back(ClipEvent::Ended),
                PlayerEvent::Error(e) => self.pendentes.push_back(ClipEvent::Error(e.to_string())),
                PlayerEvent::StateChanged(PlayerState::Error(e)) => {
                    self.pendentes.push_back(ClipEvent::Error(e.to_string()));
                }
                _ => {}
            }
        }
    }

    /// Começa (ou continua) a reprodução.
    pub fn play(&self) {
        self.player.play();
    }

    /// Pausa a reprodução (imagem e relógio congelam juntos).
    pub fn pause(&self) {
        self.player.pause();
    }

    /// Salta para o momento dado (preciso a quadro; vale com pausa).
    pub fn seek(&self, para: Duration) {
        self.player.seek(para);
    }

    /// Volume 0.0..=1.0 (grampeado); vale na hora, também no PCM da bomba.
    pub fn set_volume(&self, volume: f32) {
        self.player.set_volume(volume);
    }

    /// Posição atual da reprodução.
    pub fn position(&self) -> Duration {
        self.player.position()
    }

    /// Duração total, quando a fonte informa.
    pub fn duration(&self) -> Option<Duration> {
        self.player.duration()
    }

    /// O próximo quadro novo, ou `None` se nenhum venceu desde a última
    /// chamada. Chamar a cada quadro da UI, como um mostrador faria.
    /// Drena os eventos junto: no modo loop, o recomeço não depende de
    /// alguém chamar [`Clip::poll_event`].
    pub fn poll_frame(&mut self) -> Option<ClipFrame> {
        self.drenar();
        let quadro = self.player.current_frame()?;
        match quadro {
            VideoFrame::Bgra {
                width,
                height,
                bgra,
                pts,
            } => {
                if matches!(&self.ultimo, Some(Entregue::Bgra(a)) if Arc::ptr_eq(a, &bgra)) {
                    return None;
                }
                self.ultimo = Some(Entregue::Bgra(Arc::clone(&bgra)));
                Some(ClipFrame {
                    width,
                    height,
                    bgra,
                    pts,
                })
            }
            VideoFrame::Yuv(y) => {
                if matches!(&self.ultimo, Some(Entregue::Yuv(a)) if Arc::ptr_eq(a, &y)) {
                    return None;
                }
                // Reserva: pedimos BGRA, mas um backend pode entregar planos.
                let mut fora = Vec::new();
                alhazen_core::convert::frame_to_bgra(&y, &mut fora).ok()?;
                self.ultimo = Some(Entregue::Yuv(Arc::clone(&y)));
                Some(ClipFrame {
                    width: y.width,
                    height: y.height,
                    bgra: Arc::from(fora),
                    pts: y.pts,
                })
            }
            // DmaBuf/Native: formatos que não pedimos (`frame_formats` só BGRA).
            _ => None,
        }
    }

    /// O próximo evento pendente, ou `None`. Avisos e `FrameReady` não
    /// chegam aqui: o mostrador só precisa do fim e do erro fatal.
    pub fn poll_event(&mut self) -> Option<ClipEvent> {
        if let Some(e) = self.pendentes.pop_front() {
            return Some(e);
        }
        self.drenar();
        self.pendentes.pop_front()
    }

    /// Quadros decodificados que chegaram tarde demais para mostrar (soma do
    /// descarte do mostrador com o do fio de decode). Usado pelo `bench`.
    pub fn dropped_frames(&self) -> u64 {
        self.player.stats().frames_dropped
    }

    /// Backend que decodifica o vídeo (`"native"`, `"vaapi"`, ...), se houver.
    pub fn video_backend(&self) -> Option<&'static str> {
        self.player.stats().video_backend
    }

    /// Se há trilha de áudio tocando (falsa sem áudio ou com áudio desligado).
    pub fn has_audio(&self) -> bool {
        self.player.has_audio()
    }

    /// Motivo da última falha da saída de áudio (`None` se o som vai bem).
    /// A falha emudece o clipe sem parar o vídeo. No modo loop (sem
    /// bomba) é sempre `None`.
    pub fn audio_error(&self) -> Option<String> {
        self.bomba.as_ref().and_then(|b| b.erro().clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s16le_grampeia_e_arredonda() {
        let mut fora = Vec::new();
        para_s16le(&[1.5, 1.0, 0.5, 0.0, -0.5, -1.0, -2.0, f32::NAN], &mut fora);
        let curtos: Vec<i16> = fora
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| i16::from_le_bytes(*p))
            .collect();
        assert_eq!(curtos, [32767, 32767, 16384, 0, -16384, -32767, -32767, 0]);
    }
}
