//! A letra de uma faixa: as linhas (com ou sem o carimbo de tempo do LRC)
//! e as marcas que a UI precisa — sincronizada, instrumental, provedora e
//! a direção de leitura.

use serde::{Deserialize, Serialize};

/// Uma linha da letra: quando começa e o que canta.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricsLine {
    /// O milissegundo em que a linha começa; `None` nas letras sem
    /// sincronia (a UI segue a música pelo relógio, não pelo carimbo).
    pub at_ms: Option<u32>,
    pub text: String,
}

/// A letra de uma faixa, de onde ela veio (TIDAL, LRCLIB).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lyrics {
    pub lines: Vec<LyricsLine>,
    /// Toda linha tem carimbo: o painel segue a música por ele.
    pub synced: bool,
    /// A fonte sabe que não há palavras (gravação instrumental): a UI
    /// mostra o estado vazio dela em vez de sumir com a aba.
    pub instrumental: bool,
    /// Quem forneceu a letra ("MUSIXMATCH", …), quando a fonte nomeia.
    pub provider: Option<String>,
    /// A letra se lê da direita para a esquerda (árabe, hebraico…).
    pub rtl: bool,
}

impl Lyrics {
    /// A linha cantada em `position_ms`: o último carimbo que já
    /// começou (`at == pos` já conta); `None` antes da primeira e
    /// em letra sem sincronia.
    pub fn active_line(&self, position_ms: u32) -> Option<usize> {
        if !self.synced {
            return None;
        }
        let started = self
            .lines
            .partition_point(|line| line.at_ms.is_some_and(|at| at <= position_ms));
        started.checked_sub(1)
    }

    /// Quanto falta até a próxima linha começar, a partir de
    /// `position_ms`. A linha que começa exatamente em `position_ms`
    /// já começou, então ela não conta.
    pub fn until_next_line(&self, position_ms: u32) -> Option<u32> {
        if !self.synced {
            return None;
        }
        let started = self
            .lines
            .partition_point(|line| line.at_ms.is_some_and(|at| at <= position_ms));
        let at = self.lines.get(started)?.at_ms?;
        Some(at - position_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sincronizada() -> Lyrics {
        Lyrics {
            lines: vec![
                LyricsLine {
                    at_ms: Some(5_000),
                    text: "a".into(),
                },
                LyricsLine {
                    at_ms: Some(10_000),
                    text: "b".into(),
                },
                LyricsLine {
                    at_ms: Some(15_000),
                    text: "c".into(),
                },
            ],
            synced: true,
            instrumental: false,
            provider: None,
            rtl: false,
        }
    }

    #[test]
    fn active_line_at_stamp_starts() {
        let letra = sincronizada();
        // Antes do primeiro carimbo, ninguém canta.
        assert_eq!(letra.active_line(0), None);
        assert_eq!(letra.active_line(4_999), None);
        // O carimbo que bateu já começou.
        assert_eq!(letra.active_line(5_000), Some(0));
        assert_eq!(letra.active_line(9_999), Some(0));
        assert_eq!(letra.active_line(10_000), Some(1));
        assert_eq!(letra.active_line(99_000), Some(2));
        // Letra sem sincronia nunca tem linha ativa.
        let plana = Lyrics {
            synced: false,
            ..letra.clone()
        };
        assert_eq!(plana.active_line(10_000), None);
    }

    #[test]
    fn until_next_line_counts_from_position() {
        let letra = sincronizada();
        // A espera é até o próximo carimbo, a partir da posição.
        assert_eq!(letra.until_next_line(0), Some(5_000));
        assert_eq!(letra.until_next_line(5_000), Some(5_000));
        assert_eq!(letra.until_next_line(9_999), Some(1));
        assert_eq!(letra.until_next_line(15_000), None);
        // Sem sincronia não há próxima linha.
        let plana = Lyrics {
            synced: false,
            ..letra.clone()
        };
        assert_eq!(plana.until_next_line(0), None);
    }
}
