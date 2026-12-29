//! Aposentadoria de quadros da capa animada: cada quadro novo vira
//! textura no atlas do GPUI, e soltar o anterior na hora destrói textura
//! que a GPU ainda pode estar amostrando. A fila segura os últimos
//! `delay` quadros e só devolve os mais antigos para `drop_image`.
//!
//! Padrão portado do `Retired` do alhazen-gpui (ver `player.rs` nos labs).

use std::collections::VecDeque;
use std::sync::Arc;

use gpui_kit::RenderImage;

/// Quadros que saíram da tela, do mais antigo ao mais novo: cada um só
/// sai daqui (para `drop_image`) quando `delay` quadros mais novos já o
/// substituíram.
#[derive(Debug, Default)]
pub struct FrameRetire {
    fila: VecDeque<Arc<RenderImage>>,
    delay: usize,
}

impl FrameRetire {
    /// Nova fila que segura até `delay` quadros aposentados.
    pub fn new(delay: usize) -> Self {
        Self {
            fila: VecDeque::new(),
            delay,
        }
    }

    /// Quantos quadros seguem segurados (nunca passa de `delay`).
    pub fn len(&self) -> usize {
        self.fila.len()
    }

    /// Aposenta `antigo`; devolve os quadros que já podem sair do atlas,
    /// em ordem (do mais antigo ao mais novo).
    pub fn push(&mut self, antigo: Arc<RenderImage>) -> Vec<Arc<RenderImage>> {
        self.fila.push_back(antigo);
        let excesso = self.fila.len().saturating_sub(self.delay);
        self.fila.drain(..excesso).collect()
    }

    /// Devolve tudo que ainda estava segurado, em ordem, esvaziando a fila.
    pub fn drain_all(&mut self) -> Vec<Arc<RenderImage>> {
        self.fila.drain(..).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Um quadro sintético 2x2 para encher a fila sem vídeo de verdade.
    fn quadro(n: u8) -> Arc<RenderImage> {
        let mut rgba = image::RgbaImage::new(2, 2);
        for pixel in rgba.pixels_mut() {
            pixel.0 = [n, n, n, 255];
        }
        Arc::new(RenderImage::new(vec![image::Frame::new(rgba)]))
    }

    #[test]
    fn retire_atrasa_tres_quadros() {
        let mut fila = FrameRetire::new(3);
        let quadros: Vec<_> = (1..=4).map(quadro).collect();
        assert!(fila.push(Arc::clone(&quadros[0])).is_empty());
        assert!(fila.push(Arc::clone(&quadros[1])).is_empty());
        assert!(fila.push(Arc::clone(&quadros[2])).is_empty());
        // O quarto aposenta o primeiro; a GPU já pintou três por cima.
        let soltos = fila.push(Arc::clone(&quadros[3]));
        assert_eq!(soltos.len(), 1);
        assert!(Arc::ptr_eq(&soltos[0], &quadros[0]));
        assert_eq!(fila.len(), 3);
    }

    #[test]
    fn drain_all_devolve_tudo_em_ordem() {
        let mut fila = FrameRetire::new(3);
        let quadros: Vec<_> = (1..=5).map(quadro).collect();
        let mut soltos = Vec::new();
        for q in &quadros {
            soltos.extend(fila.push(Arc::clone(q)));
        }
        // Cinco empurrados com atraso 3: dois já saíram, três segurados.
        assert_eq!(soltos.len(), 2);
        assert!(Arc::ptr_eq(&soltos[0], &quadros[0]));
        assert!(Arc::ptr_eq(&soltos[1], &quadros[1]));
        let resto = fila.drain_all();
        assert_eq!(resto.len(), 3);
        for (devolvido, original) in resto.iter().zip(quadros[2..].iter()) {
            assert!(Arc::ptr_eq(devolvido, original));
        }
        assert_eq!(fila.len(), 0);
    }

    #[test]
    fn pendentes_nunca_passam_do_atraso() {
        // 1280² sintético não precisa: o que conta é o teto da fila, que
        // vale para qualquer tamanho de quadro.
        let mut fila = FrameRetire::new(3);
        for i in 0..20u8 {
            fila.push(quadro(i));
            assert!(
                fila.len() <= 3,
                "fila com {} quadros no passo {i}",
                fila.len()
            );
        }
    }
}
