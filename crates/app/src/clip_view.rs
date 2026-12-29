//! Mostrador de clipe (vídeo do artista): pinta os quadros do `talune-clip`
//! com `object-fit: contain`, barra de progresso com seek por clique,
//! play/pause e volume.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::base::ElementExt;
use gpui_kit::component::{Icon, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AppContext, Bounds, Context, Entity, EventEmitter, InteractiveElement, IntoElement,
    MouseButton, MouseDownEvent, ObjectFit, ParentElement, Pixels, Render, Size,
    StatefulInteractiveElement, Styled, StyledImage, Window, div, img, point, px, size,
};
use talune_clip::{Clip, ClipEvent, ClipFrame};

use crate::frame_retire::FrameRetire;
use crate::theme::tokens::color;

/// Eventos do mostrador para quem o hospeda (a shell assina).
#[derive(Clone, Debug)]
pub enum ClipViewEvent {
    /// Falha fatal do clipe: quem hospeda volta ao estado anterior.
    Erro(String),
    /// A reprodução chegou ao fim (a tela fica, oferecendo replay).
    Fim,
    /// O slider do clipe pediu este volume: quem hospeda adota como o
    /// volume único da UI (vale para o clipe e para o motor).
    Volume(f32),
}

/// Encaixa o quadro na área (`object-fit: contain`): o maior retângulo com
/// a proporção do quadro que cabe na área, centrado nela. Quadro ou área
/// sem dimensão devolve Bounds zerado (nada para encaixar).
/// A pintura delega o contain ao renderizador (`ObjectFit::Contain`); esta
/// função fixa a conta em teste para o dia em que o layout for manual.
#[allow(dead_code)]
pub fn fit_contain(quadro: Size<Pixels>, area: Size<Pixels>) -> Bounds<Pixels> {
    let (qw, qh) = (quadro.width.as_f32(), quadro.height.as_f32());
    let (aw, ah) = (area.width.as_f32(), area.height.as_f32());
    if qw <= 0.0 || qh <= 0.0 || aw <= 0.0 || ah <= 0.0 {
        return Bounds::new(point(px(0.0), px(0.0)), size(px(0.0), px(0.0)));
    }
    // A dimensão que limita encosta exata; a outra sai da proporção.
    let (w, h) = if aw / qw < ah / qh {
        (aw, qh * aw / qw)
    } else {
        (qw * ah / qh, ah)
    };
    Bounds::new(
        point(px((aw - w) / 2.0), px((ah - h) / 2.0)),
        size(px(w), px(h)),
    )
}

/// Fração 0..=1 do clique na horizontal da faixa (clique fora grampa nas
/// bordas; faixa sem largura devolve 0). Vale para o progresso e para o
/// volume: ambos são frações de uma faixa horizontal.
pub fn progress_from_click(x: Pixels, faixa: Bounds<Pixels>) -> f32 {
    if faixa.size.width.as_f32() <= 0.0 {
        return 0.0;
    }
    ((x - faixa.origin.x) / faixa.size.width).clamp(0.0, 1.0)
}

/// Vira um quadro BGRA do clipe em imagem pronta para o `img`, com alfa
/// opaco (o vídeo não tem transparência). Quadro sem dimensão ou com
/// tamanho incoerente cai fora (`None`).
fn imagem_do_quadro(quadro: &ClipFrame) -> Option<Arc<gpui_kit::RenderImage>> {
    if quadro.width == 0 || quadro.height == 0 {
        return None;
    }
    let esperados = quadro.width as usize * quadro.height as usize * 4;
    if quadro.bgra.len() != esperados {
        return None;
    }
    let mut rgba = image::RgbaImage::new(quadro.width, quadro.height);
    let (quartetos, _) = quadro.bgra.as_chunks::<4>();
    for (pixel, bgra) in rgba.pixels_mut().zip(quartetos) {
        pixel.0 = [bgra[2], bgra[1], bgra[0], 255];
    }
    Some(Arc::new(gpui_kit::RenderImage::new(vec![
        image::Frame::new(rgba),
    ])))
}

/// `m:ss` da posição, com ` / m:ss` da duração quando conhecida.
fn formatar_tempo(posicao: f64, duracao: Option<f64>) -> String {
    fn parte(segs: f64) -> String {
        let total = segs.max(0.0) as u64;
        format!("{}:{:02}", total / 60, total % 60)
    }
    match duracao {
        Some(duracao) => format!("{} / {}", parte(posicao), parte(duracao)),
        None => parte(posicao),
    }
}

fn icone(nome: &str, tint: u32) -> Icon {
    Icon::empty()
        .path(format!("talune/icons/{nome}.svg"))
        .with_size(px(20.0))
        .text_color(gpui_kit::rgba(tint))
}

/// O mostrador de um clipe aberto: bombeia `poll_frame`/`poll_event` num
/// timer próprio, aposenta cada quadro trocado no `FrameRetire` e emite
/// [`ClipViewEvent`] para quem o hospeda.
pub struct ClipView {
    clip: Clip,
    atual: Option<Arc<gpui_kit::RenderImage>>,
    retire: FrameRetire,
    tocando: bool,
    posicao: Duration,
    duracao: Option<Duration>,
    volume: f32,
    erro: Option<String>,
    progresso_bounds: Option<Bounds<Pixels>>,
    volume_bounds: Option<Bounds<Pixels>>,
    timer: u64,
}

impl ClipView {
    /// Cria o mostrador e já começa a tocar (entrar no clipe é dar play).
    pub fn new(clip: Clip, cx: &mut impl AppContext) -> Entity<Self> {
        cx.new(|cx| {
            let mut vista = Self {
                clip,
                atual: None,
                retire: FrameRetire::new(3),
                tocando: true,
                posicao: Duration::ZERO,
                duracao: None,
                volume: 1.0,
                erro: None,
                progresso_bounds: None,
                volume_bounds: None,
                timer: 0,
            };
            vista.clip.play();
            vista.disparar_timer(cx);
            vista
        })
    }

    /// Alterna play/pause (no fim, dá replay do começo).
    pub fn alternar(&mut self) {
        if self.tocando {
            self.clip.pause();
            self.tocando = false;
            return;
        }
        if self.no_fim() {
            self.clip.seek(Duration::ZERO);
        }
        self.clip.play();
        self.tocando = true;
    }

    /// Volume 0..=1 (grampado), aplicado na hora ao clipe. Valor igual
    /// ao atual não toca no player (a shell propaga a cada pintura).
    pub fn set_volume(&mut self, volume: f32) {
        let volume = volume.clamp(0.0, 1.0);
        if (self.volume - volume).abs() < f32::EPSILON {
            return;
        }
        self.volume = volume;
        self.clip.set_volume(volume);
    }

    /// Quadros presos aqui (o atual e a fila): quem hospeda chama antes de
    /// soltar a entidade e passa cada um ao `cx.drop_image`, como a shell
    /// faz com o `CoverPlayer::aposentar_tudo`.
    pub fn aposentar_quadros(&mut self) -> Vec<Arc<gpui_kit::RenderImage>> {
        let mut soltos = self.retire.drain_all();
        if let Some(atual) = self.atual.take() {
            soltos.push(atual);
        }
        soltos
    }

    fn no_fim(&self) -> bool {
        match self.duracao {
            Some(duracao) => !duracao.is_zero() && self.posicao >= duracao,
            None => false,
        }
    }

    fn fracao(&self) -> f32 {
        match self.duracao {
            Some(duracao) if !duracao.is_zero() => {
                (self.posicao.as_secs_f64() / duracao.as_secs_f64()) as f32
            }
            _ => 0.0,
        }
    }

    /// O timer do mostrador: ~30 tiques por segundo, como o do giro. Cada
    /// passo puxa quadro novo e eventos; o token aposenta o timer de uma
    /// vista já trocada.
    fn disparar_timer(&mut self, cx: &mut Context<Self>) {
        self.timer = self.timer.wrapping_add(1);
        let timer = self.timer;
        cx.spawn(async move |vista, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(33))
                    .await;
                let vivo = vista
                    .update(cx, |vista, cx| {
                        if vista.timer != timer {
                            return false;
                        }
                        vista.bombear(cx);
                        true
                    })
                    .unwrap_or(false);
                if !vivo {
                    break;
                }
            }
        })
        .detach();
    }

    /// Um passo: quadro novo vira imagem (o anterior aposenta), eventos
    /// viram [`ClipViewEvent`]. Tocando, repinta a cada passo (o progresso
    /// anda); pausado, só quando algo muda.
    fn bombear(&mut self, cx: &mut Context<Self>) {
        let mut mudou = false;
        if let Some(quadro) = self.clip.poll_frame()
            && let Some(imagem) = imagem_do_quadro(&quadro)
        {
            if let Some(anterior) = self.atual.replace(imagem) {
                for solto in self.retire.push(anterior) {
                    cx.drop_image(solto, None);
                }
            }
            mudou = true;
        }
        self.posicao = self.clip.position();
        self.duracao = self.clip.duration();
        while let Some(evento) = self.clip.poll_event() {
            match evento {
                ClipEvent::Ended => {
                    self.tocando = false;
                    cx.emit(ClipViewEvent::Fim);
                    mudou = true;
                }
                ClipEvent::Error(msg) => {
                    self.erro = Some(msg.clone());
                    cx.emit(ClipViewEvent::Erro(msg));
                    mudou = true;
                }
            }
        }
        if mudou || self.tocando {
            cx.notify();
        }
    }

    /// Seek por clique na barra de progresso.
    fn seek_no_clique(&mut self, x: Pixels) {
        let (Some(faixa), Some(duracao)) = (self.progresso_bounds, self.duracao) else {
            return;
        };
        if duracao.is_zero() {
            return;
        }
        let fracao = progress_from_click(x, faixa);
        self.clip.seek(Duration::from_secs_f64(
            f64::from(fracao) * duracao.as_secs_f64(),
        ));
    }

    fn barra_progresso(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let fraco = cx.entity().downgrade();
        let fracao = self.fracao();
        let rotulo = formatar_tempo(
            self.posicao.as_secs_f64(),
            self.duracao.map(|d| d.as_secs_f64()),
        );
        h_flex()
            .w_full()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                    .child(rotulo),
            )
            .child(
                div()
                    .id("clip-progresso")
                    .flex_1()
                    .h(px(16.0))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|vista, evento: &MouseDownEvent, _, cx| {
                            vista.seek_no_clique(evento.position.x);
                            cx.notify();
                        }),
                    )
                    .on_prepaint(move |bounds, _, cx| {
                        let _ = fraco.update(cx, |vista, _| {
                            vista.progresso_bounds = Some(bounds);
                        });
                    })
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .h(px(4.0))
                            .rounded(px(999.0))
                            .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                            .child(
                                div()
                                    .absolute()
                                    .left(px(0.0))
                                    .top(px(0.0))
                                    .bottom(px(0.0))
                                    .w(gpui_kit::relative(fracao))
                                    .rounded(px(999.0))
                                    .bg(gpui_kit::rgba(color::TEXT_PRIMARY)),
                            ),
                    ),
            )
    }

    fn controles(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let fraco = cx.entity().downgrade();
        let icone_play = if self.tocando { "bx-pause" } else { "bx-play" };
        let icone_volume = if self.volume <= 0.0 {
            "bx-volume-mute"
        } else {
            "bx-volume-full"
        };
        h_flex()
            .w_full()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .id("clip-play-pause")
                    .cursor_pointer()
                    .on_click(cx.listener(|vista, _, _, cx| {
                        vista.alternar();
                        cx.notify();
                    }))
                    .child(icone(icone_play, color::TEXT_PRIMARY)),
            )
            .child(icone(icone_volume, color::TEXT_SECONDARY))
            .child(
                div()
                    .id("clip-volume")
                    .w(px(96.0))
                    .h(px(16.0))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|vista, evento: &MouseDownEvent, _, cx| {
                            if let Some(faixa) = vista.volume_bounds {
                                let fracao = progress_from_click(evento.position.x, faixa);
                                // Quem hospeda adota como volume único.
                                cx.emit(ClipViewEvent::Volume(fracao));
                            }
                            cx.notify();
                        }),
                    )
                    .on_prepaint(move |bounds, _, cx| {
                        let _ = fraco.update(cx, |vista, _| {
                            vista.volume_bounds = Some(bounds);
                        });
                    })
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .h(px(4.0))
                            .rounded(px(999.0))
                            .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                            .child(
                                div()
                                    .absolute()
                                    .left(px(0.0))
                                    .top(px(0.0))
                                    .bottom(px(0.0))
                                    .w(gpui_kit::relative(self.volume))
                                    .rounded(px(999.0))
                                    .bg(gpui_kit::rgba(color::TEXT_PRIMARY)),
                            ),
                    ),
            )
    }
}

impl EventEmitter<ClipViewEvent> for ClipView {}

impl Render for ClipView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .gap(px(8.0))
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .min_h_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(gpui_kit::rgba(0x000000FF))
                    .rounded(px(8.0))
                    .when_some(self.atual.clone(), |area, quadro| {
                        area.child(img(quadro).size_full().object_fit(ObjectFit::Contain))
                    }),
            )
            .child(self.barra_progresso(cx))
            .child(self.controles(cx))
    }
}

impl Drop for ClipView {
    fn drop(&mut self) {
        // Solta as referências (a saída do atlas precisa do `cx`: quem
        // hospeda chama `aposentar_quadros` antes — como a shell faz com
        // o `CoverPlayer::aposentar_tudo`).
        self.retire.drain_all();
        self.atual = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{px, size};

    #[test]
    fn fit_contain_cabe_e_centraliza() {
        // Quadro 16:9 na área quadrada: encosta nas laterais, centra na altura.
        let faixa = fit_contain(size(px(1920.0), px(1080.0)), size(px(800.0), px(800.0)));
        assert_eq!(faixa.origin.x, px(0.0));
        assert_eq!(faixa.origin.y, px(175.0));
        assert_eq!(faixa.size.width, px(800.0));
        assert_eq!(faixa.size.height, px(450.0));
        // Quadro vertical na área larga: encosta no topo, centra na largura.
        let faixa = fit_contain(size(px(1080.0), px(1920.0)), size(px(800.0), px(600.0)));
        assert_eq!(faixa.size.width, px(337.5));
        assert_eq!(faixa.size.height, px(600.0));
        assert_eq!(faixa.origin.x, px(231.25));
        assert_eq!(faixa.origin.y, px(0.0));
    }

    #[test]
    fn fit_contain_sem_dimensao_zera() {
        let vazio = fit_contain(size(px(0.0), px(1080.0)), size(px(800.0), px(600.0)));
        assert_eq!(vazio.size.width, px(0.0));
        assert_eq!(vazio.size.height, px(0.0));
        let vazio = fit_contain(size(px(1920.0), px(1080.0)), size(px(0.0), px(0.0)));
        assert_eq!(vazio.size.width, px(0.0));
        assert_eq!(vazio.size.height, px(0.0));
    }

    #[test]
    fn progress_from_click_fracao_e_bordas() {
        let faixa = fit_contain(size(px(100.0), px(10.0)), size(px(100.0), px(10.0)));
        assert_eq!(progress_from_click(px(0.0), faixa), 0.0);
        assert_eq!(progress_from_click(px(50.0), faixa), 0.5);
        assert_eq!(progress_from_click(px(100.0), faixa), 1.0);
        // Fora da faixa grampa, sem passar de 0..=1.
        assert_eq!(progress_from_click(px(-30.0), faixa), 0.0);
        assert_eq!(progress_from_click(px(400.0), faixa), 1.0);
    }

    #[test]
    fn progress_from_click_sem_largura_zera() {
        let faixa = fit_contain(size(px(0.0), px(0.0)), size(px(100.0), px(10.0)));
        assert_eq!(progress_from_click(px(50.0), faixa), 0.0);
    }

    #[test]
    fn quadro_bgra_vira_rgba_opaco() {
        let quadro = talune_clip::ClipFrame {
            width: 2,
            height: 1,
            bgra: std::sync::Arc::from([10u8, 20, 30, 0, 40, 50, 60, 255]),
            pts: std::time::Duration::ZERO,
        };
        let imagem = imagem_do_quadro(&quadro).expect("quadro íntegro vira imagem");
        let bytes = imagem.as_bytes(0).expect("bytes do quadro");
        // BGR -> RGB, alfa sempre opaco (o vídeo não tem transparência).
        assert_eq!(bytes, &[30, 20, 10, 255, 60, 50, 40, 255]);
    }

    #[test]
    fn quadro_sem_dimensao_ou_tamanho_cai_fora() {
        let vazio = talune_clip::ClipFrame {
            width: 0,
            height: 0,
            bgra: std::sync::Arc::from([]),
            pts: std::time::Duration::ZERO,
        };
        assert!(imagem_do_quadro(&vazio).is_none());
        let curto = talune_clip::ClipFrame {
            width: 2,
            height: 1,
            bgra: std::sync::Arc::from([1u8, 2, 3]),
            pts: std::time::Duration::ZERO,
        };
        assert!(imagem_do_quadro(&curto).is_none());
    }

    #[test]
    fn tempo_em_minutos_e_segundos() {
        assert_eq!(formatar_tempo(0.0, None), "0:00");
        assert_eq!(formatar_tempo(65.0, Some(185.0)), "1:05 / 3:05");
        assert_eq!(formatar_tempo(3599.0, Some(3600.0)), "59:59 / 60:00");
    }
}
