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

use std::sync::{
    Arc, OnceLock,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

use gpui_kit::RenderImage;
use talune_engine::h264::{Decoder, Frame, H264Error};

/// Os parâmetros do `avcC`: SPS, PPS e o tamanho do prefixo dos NALs.
type ParametrosAvcc = (Vec<Vec<u8>>, Vec<Vec<u8>>, usize);

/// O quadrado do detail de álbum em que o loop aparece, em pixels
/// (espelha o tamanho pintado no detail da shell).
pub const DETAIL_COVER_PX: u32 = 224;

/// O tamanho pedido para o now-playing fullscreen, em pixels: o teto
/// servido (1280), sem downscale na tira — o lado pintado na tela é
/// dinâmico (ver `now_playing_cover_lado` na shell).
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

/// Quantos quadros o loop guarda, no máximo (~11 s a 30 fps; o resto é
/// descartado para a tira não estourar a RAM — no quadrado do detail
/// em 320 px, ~0,4 MB por quadro, então o teto pesa ~135 MB; na
/// miniatura da barra é uma fração disso). O loop real
/// medido do RAM (10th Anniversary) tem 300 quadros em 10 s: o teto
/// cobre o clipe inteiro com folga. No fullscreen o servido é 1280 e
/// vale ainda o teto de bytes ([`LOOP_FULLSCREEN_BYTES`]), que corta
/// do fim o que passar dele.
pub const MAX_LOOP_FRAMES: usize = 330;

/// O teto da tira na RAM (o `img` escala na pintura): cada quadro
/// guarda o tamanho servido para o seu quadrado, sem upscale — só o
/// que passa deste teto é reduzido para ele.
pub const LOOP_STORE_PX: u32 = 320;

/// Se o decodificador H.264 está por perto (a OpenH264 do motor, aberta
/// em tempo de execução): sem ele, só a capa fixa. A sonda abre a
/// biblioteca uma vez por processo.
pub fn decoder_present() -> bool {
    static CACHE: OnceLock<bool> = OnceLock::new();
    *CACHE.get_or_init(|| {
        if Decoder::load().is_some() {
            true
        } else {
            log::warn!("OpenH264 ausente; capas animadas ficam na fixa");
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

/// A tira do loop mudo: os quadros prontos para o `img`, a URL que os
/// gerou (o gate pode mudar no meio) e o cursor do timer.
pub struct CoverLoop {
    url: String,
    frames: Vec<Arc<RenderImage>>,
    /// O quadro pintado agora (só o timer da shell mexe).
    index: usize,
    /// Cadência real do clipe (quadros/s), para o passo do timer.
    fps: f64,
    /// Relógio do loop: o quadro visível deriva dele, não de contagem.
    started: Instant,
}

impl CoverLoop {
    pub fn new_with_fps(url: String, frames: Vec<Arc<RenderImage>>, fps: f64) -> Self {
        debug_assert!(!frames.is_empty());
        Self {
            url,
            frames,
            index: 0,
            fps: effective_fps(fps),
            started: Instant::now(),
        }
    }

    /// O instante em que o loop começou (base do relógio do timer).
    pub fn started_at(&self) -> Instant {
        self.started
    }

    /// Pinta o quadro que o relógio pede `elapsed` após o começo.
    /// Devolve se o quadro mudou (a shell só repinta nesse caso).
    pub fn show_elapsed(&mut self, elapsed: Duration) -> bool {
        let novo = frame_index_at(elapsed, self.fps, self.frames.len());
        let mudou = novo != self.index;
        self.index = novo;
        mudou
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
        self.frames.get(self.index % self.frames.len().max(1))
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

/// Decodifica o mp4 do loop em quadros: com ISO-BMFF (`ftyp`), demuxa
/// antes; com Annex B cru, agrupa os NALs por access unit e alimenta o
/// `decode` uma vez por unidade. Qualquer erro pede a fixa, então a
/// resposta é vazia; o teto é o [`MAX_LOOP_FRAMES`]. `cancelado` sai
/// antes do próximo NAL (a troca de álbum aposenta a baixa em voo).
pub fn decode_loop_frames_cancelavel(
    mut decode: impl FnMut(Option<&[u8]>) -> Result<Option<Frame>, H264Error>,
    bytes: &[u8],
    cancelado: &AtomicBool,
) -> Vec<Frame> {
    let annex_b;
    let fluxo: &[u8] = if is_mp4(bytes) {
        let Some(demuxado) = demux_mp4_para_annex_b(bytes) else {
            return Vec::new();
        };
        annex_b = demuxado;
        &annex_b
    } else {
        bytes
    };
    let mut frames = Vec::new();
    let mut emitidos_fluxo = 0usize;
    let mut emitidos_flush = 0usize;
    let mut alimentadas = 0usize;
    let mut primeira_au: Option<Vec<u8>> = None;
    let mut unidade: Vec<u8> = Vec::new();
    for nal in fatiar(fluxo) {
        if cancelado.load(Ordering::Relaxed) {
            return Vec::new();
        }
        let Some((cabeca, _)) = nal.split_first() else {
            continue;
        };
        let kind = cabeca & 0x1f;
        unidade.extend_from_slice(&[0, 0, 0, 1]);
        unidade.extend_from_slice(nal);
        if !(1..=5).contains(&kind) {
            continue;
        }
        alimentadas += 1;
        if primeira_au.is_none() {
            primeira_au = Some(unidade.clone());
        }
        match decode(Some(&unidade)) {
            Ok(Some(quadro)) => {
                emitidos_fluxo += 1;
                frames.push(quadro);
                if frames.len() >= MAX_LOOP_FRAMES {
                    break;
                }
            }
            Ok(None) => {}
            Err(_) => return Vec::new(),
        }
        unidade.clear();
    }
    // Fim do fluxo: drena o buffer de reordenação do decodificador
    // (os últimos quadros; sem isto o loop pula o rabo do clipe).
    if !cancelado.load(Ordering::Relaxed) {
        loop {
            if cancelado.load(Ordering::Relaxed) || frames.len() >= MAX_LOOP_FRAMES {
                break;
            }
            match decode(None) {
                Ok(Some(quadro)) => {
                    emitidos_flush += 1;
                    frames.push(quadro);
                }
                _ => break,
            }
        }
    }
    // Último recurso de fim de fluxo: realimenta a primeira AU (IDR) —
    // o decodificador libera o que segurava na reordenação antes dela;
    // a duplicata do primeiro quadro encerra a drenagem (não entra).
    if !cancelado.load(Ordering::Relaxed)
        && frames.len() < MAX_LOOP_FRAMES
        && let Some(au) = &primeira_au
    {
        for _ in 0..8 {
            if cancelado.load(Ordering::Relaxed) || frames.len() >= MAX_LOOP_FRAMES {
                break;
            }
            match decode(Some(au)) {
                Ok(Some(quadro)) => {
                    let duplicata = !frames.is_empty()
                        && quadro.width == frames[0].width
                        && quadro.height == frames[0].height
                        && quadro.rgb == frames[0].rgb;
                    if duplicata {
                        break;
                    }
                    emitidos_flush += 1;
                    frames.push(quadro);
                }
                _ => break,
            }
        }
    }
    log::info!(
        target: "talune_app::perf",
        "decode loop: {alimentadas} AUs, {emitidos_fluxo} no fluxo + {emitidos_flush} no flush (total {})",
        frames.len()
    );
    frames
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

/// Vira os quadros decodificados em imagens prontas para o `img`, no
/// tamanho servido (o do quadrado da superfície), só reduzindo o que
/// passa do teto [`LOOP_STORE_PX`]: o que não tem dimensão ou tamanho
/// íntegro cai fora.
pub fn loop_images(frames: Vec<Frame>) -> Vec<Arc<RenderImage>> {
    frames
        .into_iter()
        .filter(frame_integro)
        .map(|frame| {
            let rgba = rgba_do_frame(&frame);
            let pronto = if frame.width <= LOOP_STORE_PX && frame.height <= LOOP_STORE_PX {
                rgba
            } else {
                image::imageops::resize(
                    &rgba,
                    LOOP_STORE_PX,
                    LOOP_STORE_PX,
                    image::imageops::FilterType::Triangle,
                )
            };
            Arc::new(RenderImage::new(vec![image::Frame::new(pronto)]))
        })
        .collect()
}

/// O teto da tira do fullscreen na RAM (256 MB): com o nativo servido
/// (1280² ≈ 6,5 MB por quadro RGBA), o clipe inteiro não caberia — o
/// que passa do teto é cortado do fim, e a tira começa do primeiro
/// quadro.
pub const LOOP_FULLSCREEN_BYTES: usize = 256 * 1024 * 1024;

/// Quantos quadros do começo cabem no teto de bytes do fullscreen, com
/// `por_quadro` bytes cada: o resto é cortado do fim.
fn quadros_que_cabem(quantidade: usize, por_quadro: usize) -> usize {
    if por_quadro == 0 {
        return 0;
    }
    quantidade.min(LOOP_FULLSCREEN_BYTES / por_quadro)
}

/// A tira do fullscreen: sem downscale (guarda o nativo servido) e com
/// o teto de bytes — o que passar dele é cortado do fim. O que não tem
/// dimensão ou tamanho íntegro cai fora, como na barra/detail.
pub fn loop_images_fullscreen(frames: Vec<Frame>) -> Vec<Arc<RenderImage>> {
    let integros: Vec<Frame> = frames.into_iter().filter(frame_integro).collect();
    let por_quadro = integros
        .first()
        .map(|frame| frame.width as usize * frame.height as usize * 4)
        .unwrap_or(0);
    let cabem = quadros_que_cabem(integros.len(), por_quadro);
    integros
        .into_iter()
        .take(cabem)
        .map(|frame| {
            Arc::new(RenderImage::new(vec![image::Frame::new(rgba_do_frame(
                &frame,
            ))]))
        })
        .collect()
}

/// Baixa-e-decodifica já resolvidos (bytes do mp4 -> tira pronta). Roda
/// fora da thread de UI; `None` em qualquer falha pede a capa fixa.
/// O fullscreen guarda o nativo servido (sem downscale, com o teto de
/// bytes); as demais superfícies reduzem para [`LOOP_STORE_PX`].
/// A cadência é a nativa do mp4, ou 30 fps quando ele não a revela.
pub fn decode_to_loop(
    url: &str,
    bytes: &[u8],
    cancelado: &AtomicBool,
    surface: CoverSurface,
) -> Option<CoverLoop> {
    let mut decodificador = Decoder::load()?;
    let frames = decode_loop_frames_cancelavel(
        |entrada| match entrada {
            Some(chunk) => decodificador.decode(chunk),
            None => decodificador.flush(),
        },
        bytes,
        cancelado,
    );
    let imagens = match surface {
        CoverSurface::NowPlaying => loop_images_fullscreen(frames),
        _ => loop_images(frames),
    };
    if imagens.is_empty() {
        return None;
    }
    let fps = if is_mp4(bytes) {
        fps_do_mp4(bytes)
    } else {
        None
    }
    .unwrap_or(LOOP_FPS);
    log::info!(
        target: "talune_app::perf",
        "capa animada: {} quadros a {fps:.2} fps",
        imagens.len()
    );
    Some(CoverLoop::new_with_fps(url.to_string(), imagens, fps))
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

    fn decode_fake(bytes: &[u8], cancelado: &AtomicBool, chamadas: &mut usize) -> Vec<Frame> {
        decode_loop_frames_cancelavel(
            |entrada: Option<&[u8]>| {
                if entrada.is_some() {
                    *chamadas += 1;
                }
                Ok::<Option<Frame>, H264Error>(if entrada.is_some() {
                    Some(solid_frame([1, 2, 3]))
                } else {
                    None
                })
            },
            bytes,
            cancelado,
        )
    }

    #[test]
    fn loop_agrupa_por_access_unit_e_para_no_cancelamento() {
        let bytes = [
            [0u8, 0, 0, 1, 0x65, 0xaa].as_slice(),
            [0, 0, 0, 1, 0x67, 0x42].as_slice(),
            [0, 0, 0, 1, 0x61, 0xbb].as_slice(),
            [0, 0, 1, 0x65, 0xcc].as_slice(),
        ]
        .concat();
        let livre = AtomicBool::new(false);
        let mut chamadas = 0;
        let quadros = decode_fake(&bytes, &livre, &mut chamadas);
        // 3 AUs do fluxo + 1 realimentação da primeira na drenagem
        // (a duplicata é descartada e não entra na tira).
        assert_eq!(chamadas, 4);
        assert_eq!(quadros.len(), 3);

        let cancelado = AtomicBool::new(true);
        let mut chamadas = 0;
        let quadros = decode_fake(&bytes, &cancelado, &mut chamadas);
        assert!(quadros.is_empty());
        assert_eq!(chamadas, 0);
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
        let imagens = loop_images(vec![
            solid_frame([1, 1, 1]),
            solid_frame([2, 2, 2]),
            solid_frame([3, 3, 3]),
        ]);
        let mut tira = CoverLoop::new_with_fps("url".into(), imagens, 10.0);
        assert_eq!(tira.index, 0);
        tira.show_elapsed(Duration::from_millis(100));
        assert_eq!(tira.index, 1);
        tira.show_elapsed(Duration::from_millis(250));
        assert_eq!(tira.index, 2);
        tira.show_elapsed(Duration::from_millis(300));
        assert_eq!(tira.index, 0);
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
    fn loop_images_preserva_nativo_fullscreen() {
        // Fullscreen não reduz: 640 continua 640 (o ruim cai fora).
        let imagens = loop_images_fullscreen(vec![
            Frame {
                width: 0,
                height: 0,
                rgb: Vec::new(),
            },
            Frame {
                width: 640,
                height: 640,
                rgb: vec![7u8; 640 * 640 * 3],
            },
        ]);
        assert_eq!(imagens.len(), 1);
        assert_eq!(imagens[0].size(0).width.0, 640);
        // O teto de 256 MB corta do fim: 330 pedidos a 1280² cabem 40.
        assert_eq!(quadros_que_cabem(330, 1280 * 1280 * 4), 40);
        assert_eq!(quadros_que_cabem(10, 16), 10);
        assert_eq!(quadros_que_cabem(5, 0), 0);
    }

    #[test]
    fn loop_images_reduz_barra() {
        // Barra/detail: o que passa de 320 desce para o teto (inalterado).
        let imagens = loop_images(vec![Frame {
            width: 640,
            height: 640,
            rgb: vec![7u8; 640 * 640 * 3],
        }]);
        assert_eq!(imagens.len(), 1);
        assert_eq!(imagens[0].size(0).width.0, LOOP_STORE_PX as i32);
    }

    #[test]
    fn fps_nativo_sem_cap() {
        // O clipe manda: 60 nativos ficam 60, sem teto de 30.
        let imagens = loop_images(vec![solid_frame([1, 2, 3]), solid_frame([4, 5, 6])]);
        let tira = CoverLoop::new_with_fps("url".into(), imagens, 60.0);
        assert_eq!(tira.fps(), 60.0);
        assert_eq!(
            frame_index_at(std::time::Duration::from_secs(1), tira.fps(), 7),
            60 % 7
        );
    }

    #[test]
    fn quadro_ruim_nao_vira_imagem_e_bom_vira_320() {
        let imagens = loop_images(vec![
            Frame {
                width: 0,
                height: 0,
                rgb: Vec::new(),
            },
            Frame {
                width: 2,
                height: 2,
                rgb: vec![0; 5],
            },
            solid_frame([10, 20, 30]),
        ]);
        assert_eq!(imagens.len(), 1);
        assert_eq!(imagens[0].frame_count(), 1);
        // Sem upscale: o quadro guarda o tamanho servido (2px aqui);
        // o teto de 320 só reduz o que passa dele.
        assert_eq!(imagens[0].size(0).width.0, 2);
        let grandes = loop_images(vec![Frame {
            width: 640,
            height: 640,
            rgb: vec![7u8; 640 * 640 * 3],
        }]);
        assert_eq!(grandes.len(), 1);
        assert_eq!(grandes[0].size(0).width.0, LOOP_STORE_PX as i32);
        let mut tira = CoverLoop::new_with_fps("url".into(), imagens, LOOP_FPS);
        assert!(tira.current().is_some());
        // Tira de um quadro só: o relógio roda e ela fica no mesmo.
        tira.show_elapsed(std::time::Duration::from_secs(1));
        assert_eq!(tira.index, 0);
    }
}
