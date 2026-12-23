//! Como a letra sincronizada segue a música: a linha ativa descansa a
//! um quarto da vista, o scroll desliza até ela numa mola criticamente
//! amortecida, um scroll à mão pausa o seguir e o botão "Sincronizar
//! letras" o retoma.
//!
//! Porte das constantes e da mola de `lyrics_follow` do TidalFast (sem o
//! egui/motion de lá).
//!
//! Estado v1: o `render` da shell bombeia a mola a cada frame com o alvo
//! em pontos (`bounds_for_item` da linha ativa no descanso de um quarto
//! da vista); o seguir é destacar a ativa + deslisar até ela + acordar
//! na borda + pausar à mão + retomar na pill. Só o estilo da linha
//! (`LineStyle`, escala/opacidade) segue sem vista — lote à parte.

/// A rigidez da mola do scroll.
pub const OMEGA: f32 = 11.0;
/// O passo mais longo que a mola dá por vez.
pub const MAX_STEP: f32 = 1.0 / 30.0;
/// A mola assenta a esta distância do alvo…
pub const STOP_DISTANCE: f32 = 0.5;
/// …e abaixo desta velocidade.
pub const STOP_SPEED: f32 = 8.0;
/// Uma vista além disto do deslocamento escrito foi movida à mão.
/// Reserva testada (a pausa manual vive no `on_scroll` da vista).
#[allow(dead_code)]
pub const MOVED_BY_HAND: f32 = 2.0;
/// Onde a linha ativa descansa, como fração da vista a partir do topo.
pub const LINE_REST_AT: f32 = 25.0 / 100.0;
/// Abaixo desta largura de janela o botão de sincronizar some.
pub const SYNC_MIN_WIDTH: f32 = 768.0;
/// A linha que não canta sai nesta fração do tamanho.
pub const LINE_SCALE_INACTIVE: f32 = 0.9;
/// A linha que não canta sai nesta opacidade.
pub const LINE_OPACITY_INACTIVE: f32 = 0.55;
/// O corpo da linha no painel lateral.
pub const PANEL_FONT_SIZE: f32 = 19.0;
/// O corpo da linha em tela cheia: a largura × 0.054, entre estes.
pub const FULLSCREEN_FONT_MIN: f32 = 28.0;
/// O teto do corpo em tela cheia (ver [`fullscreen_lyrics_size`]).
pub const FULLSCREEN_FONT_MAX: f32 = 42.0;

/// O corpo da letra em tela cheia para uma janela de `largura`: 5,4% da
/// largura, entre 28 e 42 pt.
pub fn fullscreen_lyrics_size(largura: f32) -> f32 {
    (largura * 0.054).clamp(FULLSCREEN_FONT_MIN, FULLSCREEN_FONT_MAX)
}

/// O deslocamento que põe o centro da linha (`centro_linha`) no descanso
/// de um quarto da vista, limitado ao rolável.
pub fn target_offset(centro_linha: f32, altura_vista: f32, maximo: f32) -> f32 {
    (centro_linha - altura_vista * LINE_REST_AT).clamp(0.0, maximo.max(0.0))
}

/// Como a linha sai: o tamanho e a opacidade dela.
/// Sem vista neste lote (só o scroll é daqui); o `allow` cai com ela.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineStyle {
    pub scale: f32,
    pub opacity: f32,
}

#[allow(dead_code)]
impl LineStyle {
    /// O estilo assentado: cantando (1, 1) ou não (0.9, 0.55).
    pub fn settled(current: bool) -> Self {
        Self::at(if current { 1.0 } else { 0.0 })
    }

    /// O quanto a linha veio a ser a cantada, de 0 a 1.
    pub fn lit(self) -> f32 {
        ((self.scale - LINE_SCALE_INACTIVE) / (1.0 - LINE_SCALE_INACTIVE)).clamp(0.0, 1.0)
    }

    fn at(lit: f32) -> Self {
        Self {
            scale: LINE_SCALE_INACTIVE + (1.0 - LINE_SCALE_INACTIVE) * lit,
            opacity: LINE_OPACITY_INACTIVE + (1.0 - LINE_OPACITY_INACTIVE) * lit,
        }
    }
}

/// O deslize até a linha ativa.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spring {
    pos: f32,
    vel: f32,
    animating: bool,
    /// O último deslocamento posto na vista; uma vista longe dele foi rolada.
    written: Option<f32>,
}

impl Spring {
    /// Se o deslize ainda corre.
    pub fn animating(&self) -> bool {
        self.animating
    }

    /// Solta a vista, como quando o seguir pausa.
    pub fn release(&mut self) {
        *self = Self::default();
    }

    /// Se a vista em `actual` foi movida à mão desde que posta.
    /// Reserva testada (a pausa manual vive no `on_scroll` da vista).
    #[allow(dead_code)]
    pub fn moved_by_hand(&self, actual: f32) -> bool {
        self.written
            .is_some_and(|written| (actual - written).abs() >= MOVED_BY_HAND)
    }

    /// O deslocamento a pôr na vista neste frame, se for para mudar.
    /// `actual` é onde a vista está, `target` onde a linha ativa a quer,
    /// `dt` os segundos desde o último frame; `immediate` pula até lá.
    pub fn follow(&mut self, actual: f32, target: f32, dt: f32, immediate: bool) -> Option<f32> {
        if immediate {
            self.animating = false;
            self.vel = 0.0;
            self.pos = target;
            self.written = Some(target);
            return ((actual - target).abs() >= 0.01).then_some(target);
        }
        if !self.animating {
            if (actual - target).abs() < STOP_DISTANCE {
                return None;
            }
            self.pos = actual;
            self.vel = 0.0;
            self.animating = true;
        }
        let dt = dt.clamp(0.0, MAX_STEP);
        let accel = -2.0 * OMEGA * self.vel - OMEGA * OMEGA * (self.pos - target);
        self.vel += accel * dt;
        self.pos += self.vel * dt;
        if (self.pos - target).abs() < STOP_DISTANCE && self.vel.abs() < STOP_SPEED {
            self.pos = target;
            self.vel = 0.0;
            self.animating = false;
        }
        self.written = Some(self.pos);
        Some(self.pos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(spring: &mut Spring, mut at: f32, target: f32) -> (f32, usize) {
        let mut frames = 0;
        while let Some(next) = spring.follow(at, target, 1.0 / 60.0, false) {
            at = next;
            frames += 1;
            assert!(frames < 600, "o deslize nunca assenta");
            if !spring.animating() {
                break;
            }
        }
        (at, frames)
    }

    #[test]
    fn the_glide_settles_without_overshooting() {
        let mut spring = Spring::default();
        let (end, frames) = run(&mut spring, 0.0, 300.0);
        assert_eq!(end, 300.0);
        assert!(frames > 20, "um deslize, não um pulo: {frames} frames");
        assert!(!spring.animating());
    }

    #[test]
    fn a_view_moved_by_hand_pauses() {
        let mut spring = Spring::default();
        let mut at = 0.0;
        for _ in 0..5 {
            at = spring.follow(at, 400.0, 1.0 / 60.0, false).unwrap();
            assert!(!spring.moved_by_hand(at));
        }
        // Dois pontos de desvio é mão; um ponto é ruído.
        assert!(spring.moved_by_hand(at + 3.0));
        assert!(!spring.moved_by_hand(at + 1.0));
        // Solta, a mola esquece o escrito: nada é "à mão".
        spring.release();
        assert!(!spring.moved_by_hand(at + 50.0));
    }

    #[test]
    fn long_frames_take_short_steps() {
        let mut a = Spring::default();
        let mut b = Spring::default();
        let fast = a.follow(0.0, 100.0, 1.0 / 30.0, false);
        let slow = b.follow(0.0, 100.0, 2.0, false);
        assert_eq!(fast, slow);
    }

    #[test]
    fn first_placement_is_at_once() {
        let mut spring = Spring::default();
        assert_eq!(spring.follow(0.0, 500.0, 1.0 / 60.0, true), Some(500.0));
        assert!(!spring.animating());
    }

    #[test]
    fn fullscreen_size_clamps_to_band() {
        assert_eq!(fullscreen_lyrics_size(100.0), 28.0);
        let meio = fullscreen_lyrics_size(592.59);
        assert!((meio - 32.0).abs() < 0.01, "{meio}");
        assert_eq!(fullscreen_lyrics_size(2000.0), 42.0);
    }

    #[test]
    fn rest_offset_parks_line_at_a_quarter() {
        assert_eq!(target_offset(500.0, 800.0, 2000.0), 300.0);
        assert_eq!(target_offset(10.0, 800.0, 2000.0), 0.0);
        assert_eq!(target_offset(5000.0, 800.0, 2000.0), 2000.0);
    }

    #[test]
    fn lines_settle_on_their_styles() {
        assert_eq!(
            LineStyle::settled(false),
            LineStyle {
                scale: 0.9,
                opacity: 0.55
            }
        );
        assert_eq!(
            LineStyle::settled(true),
            LineStyle {
                scale: 1.0,
                opacity: 1.0
            }
        );
        assert_eq!(LineStyle::settled(false).lit(), 0.0);
        assert_eq!(LineStyle::settled(true).lit(), 1.0);
    }
}
