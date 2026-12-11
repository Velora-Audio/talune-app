//! Tokens do Talune, traduzidos de `talune-app/client/src/styles/tokens.css`.
//! Valores hex são o contrato visual: mudá-los exige mudar o CSS antes.

pub mod color {
    /// `--tl-color-accent: #33FFEE`
    pub const ACCENT: u32 = 0x33FFEEFF;
    /// `--tl-color-background: #000000`
    pub const BACKGROUND: u32 = 0x000000FF;
    /// `--tl-color-surface: #18181B`
    pub const SURFACE: u32 = 0x18181BFF;
    /// `--tl-color-surface-raised: #242429`
    pub const SURFACE_RAISED: u32 = 0x242429FF;
    /// `--tl-color-now-playing-tint: #1A1B1E`
    pub const NOW_PLAYING_TINT: u32 = 0x1A1B1EFF;
    /// `--tl-color-text-primary: #FFFFFF`
    pub const TEXT_PRIMARY: u32 = 0xFFFFFFFF;
    /// `--tl-color-text-secondary: #AFAFB6`
    pub const TEXT_SECONDARY: u32 = 0xAFAFB6FF;
    /// `--tl-color-text-muted: #787887`
    pub const TEXT_MUTED: u32 = 0x787887FF;
    /// `--tl-color-border: #FFFFFF14`
    pub const BORDER: u32 = 0xFFFFFF14;
}

pub mod size {
    /// `--tl-size-rail: 15rem`
    pub const RAIL: f32 = 240.0;
    /// `--tl-size-top-bar: 3.5rem`
    pub const TOP_BAR: f32 = 56.0;
    /// `--tl-size-player-bar: 5.5rem`
    pub const PLAYER_BAR: f32 = 88.0;
    /// `--tl-size-cover-player: 3.25rem`
    pub const COVER_PLAYER: f32 = 52.0;
    /// `--tl-size-cover-row: 2.5rem`
    pub const COVER_ROW: f32 = 40.0;
    /// `--tl-size-sidebar-row: 2.5rem`
    pub const SIDEBAR_ROW: f32 = 40.0;
    /// Linha de faixa: capa 40px + respiro 8px (`.linha-faixa` do Svelte).
    pub const TRACK_ROW: f32 = 48.0;
    /// `--tl-radius-art: 0.25rem`
    pub const RADIUS_ART: f32 = 4.0;
}

#[cfg(test)]
mod tests {
    use super::{color, size};

    #[test]
    fn tokens_match_css() {
        assert_eq!(color::ACCENT, 0x33FFEEFF);
        assert_eq!(color::BACKGROUND, 0x000000FF);
        assert_eq!(color::SURFACE, 0x18181BFF);
        assert_eq!(size::RAIL, 240.0);
        assert_eq!(size::TOP_BAR, 56.0);
        assert_eq!(size::PLAYER_BAR, 88.0);
        assert_eq!(size::COVER_PLAYER, 52.0);
        assert_eq!(color::SURFACE_RAISED, 0x242429FF);
        assert_eq!(color::NOW_PLAYING_TINT, 0x1A1B1EFF);
        assert_eq!(color::TEXT_SECONDARY, 0xAFAFB6FF);
        assert_eq!(color::TEXT_MUTED, 0x787887FF);
        assert_eq!(color::BORDER, 0xFFFFFF14);
        assert_eq!(size::COVER_ROW, 40.0);
        assert_eq!(size::SIDEBAR_ROW, 40.0);
        assert_eq!(size::TRACK_ROW, 48.0);
        assert_eq!(size::RADIUS_ART, 4.0);
    }
}
