//! Tokens do Talune, traduzidos de `talune-app/client/src/styles/tokens.css`.
//! Valores hex são o contrato visual: mudá-los exige mudar o CSS antes.

#[allow(dead_code)] // contrato visual completo: nem todo token tem uso ainda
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
    /// `--tl-color-accent-bright: #99FFF7`
    pub const ACCENT_BRIGHT: u32 = 0x99FFF7FF;
    /// `--tl-color-accent-pressed: #3D8F88`
    pub const ACCENT_PRESSED: u32 = 0x3D8F88FF;
    /// `--tl-color-danger: #FF5A5F`
    pub const DANGER: u32 = 0xFF5A5FFF;
    /// `--tl-color-disabled-surface: #242429`
    pub const DISABLED_SURFACE: u32 = 0x242429FF;
    /// `--tl-color-disabled-text: #787887`
    pub const DISABLED_TEXT: u32 = 0x787887FF;
    /// `--tl-color-focus: #33FFEE`
    pub const FOCUS: u32 = 0x33FFEEFF;
    /// `--tl-color-glass: #66EBEBFF`
    pub const GLASS: u32 = 0x66EBEBFF;
    /// `--tl-color-lyrics-inactive: #FFFFFF59`
    pub const LYRICS_INACTIVE: u32 = 0xFFFFFF59;
    /// `--tl-color-overlay-hover: #FFFFFF0F`
    pub const OVERLAY_HOVER: u32 = 0xFFFFFF0F;
    /// `--tl-color-overlay-pressed: #FFFFFF1F`
    pub const OVERLAY_PRESSED: u32 = 0xFFFFFF1F;
    /// `--tl-color-overlay-selected: #FFFFFF26`
    pub const OVERLAY_SELECTED: u32 = 0xFFFFFF26;
    /// `--tl-color-quality-hi-res: #FFD432`
    pub const QUALITY_HI_RES: u32 = 0xFFD432FF;
    /// `--tl-color-quality-lossless: #33FFEE`
    pub const QUALITY_LOSSLESS: u32 = 0x33FFEEFF;
    /// `--tl-color-quality-low: #E4E4E7`
    pub const QUALITY_LOW: u32 = 0xE4E4E7FF;
    /// `--tl-color-quality-master: #FFD432`
    pub const QUALITY_MASTER: u32 = 0xFFD432FF;
    /// `--tl-color-scrim: #000000B3`
    pub const SCRIM: u32 = 0x000000B3;
    /// `--tl-color-surface-overlay: #303036`
    pub const SURFACE_OVERLAY: u32 = 0x303036FF;
    /// Tint das pílulas da topbar com transparência ativa: sobre preto
    /// absoluto a 62% reproduz SURFACE_RAISED (mesmo tom do hero/abas).
    pub const TOPBAR_TINT: u32 = 0x3A3A42FF;
    /// Véu das players a 78%: sobre preto reproduz SURFACE_RAISED com
    /// menos conteúdo vazando (texto branco legível sobre capa clara).
    pub const PLAYER_TINT: u32 = 0x2E2E35FF;
    /// `--tl-color-accent-tint: rgba(51, 255, 238, 0.1)`
    pub const ACCENT_TINT: u32 = 0x33FFEE1A;
    /// `--tl-color-quality-hi-res-tint: rgba(255, 212, 50, 0.1)`
    pub const QUALITY_HI_RES_TINT: u32 = 0xFFD4321A;
    /// `--tl-color-quality-hi-res-stroke: rgba(255, 212, 50, 0.5)`
    pub const QUALITY_HI_RES_STROKE: u32 = 0xFFD43280;
    /// `--tl-color-quality-lossless-tint: rgba(51, 255, 238, 0.1)`
    pub const QUALITY_LOSSLESS_TINT: u32 = 0x33FFEE1A;
    /// `--tl-color-quality-lossless-stroke: rgba(51, 255, 238, 0.5)`
    pub const QUALITY_LOSSLESS_STROKE: u32 = 0x33FFEE80;
    /// `--tl-color-quality-low-tint: rgba(228, 228, 231, 0.1)`
    pub const QUALITY_LOW_TINT: u32 = 0xE4E4E71A;
    /// `--tl-color-quality-low-stroke: rgba(228, 228, 231, 0.5)`
    pub const QUALITY_LOW_STROKE: u32 = 0xE4E4E780;
    /// `--tl-color-quality-master-tint: rgba(255, 212, 50, 0.1)`
    pub const QUALITY_MASTER_TINT: u32 = 0xFFD4321A;
    /// `--tl-color-quality-master-stroke: rgba(255, 212, 50, 0.5)`
    pub const QUALITY_MASTER_STROKE: u32 = 0xFFD43280;
    /// `--tl-velo-fundo` (comum.css): surface 55% sobre background.
    pub const VELO_FUNDO: u32 = 0x0D0D0FFF;
    /// `--tl-painel-fundo`: surface 44% sobre background.
    pub const PAINEL_FUNDO: u32 = 0x0B0B0CFF;

    /// Véu de névoa da marca (fundo a 62% sobre o conteúdo), para as
    /// pílulas flutuantes da topbar — o GPUI não tem backdrop-blur por
    /// elemento, então o vidro é só a translucidez sobre o scroll.
    pub const VELO_NEVOA: u32 = 0x0000009E;
    /// `--tl-fila-fundo`: surface 42% sobre background.
    pub const FILA_FUNDO: u32 = 0x0A0A0BFF;

    /// Tint do accent (alpha 0x1A, como `ACCENT_TINT`) preservando o RGB
    /// do accent recebido — o alpha do derivado é fixo, o do original não
    /// vaza. Sobre a marca reproduz `ACCENT_TINT`.
    pub fn accent_tint(accent: u32) -> u32 {
        (accent & 0xFFFFFF00) | 0x1A
    }

    /// Accent clareado rumo ao branco (40%), preservando o alpha.
    pub fn accent_brilhante(accent: u32) -> u32 {
        mix_rgb(accent, 0xFFFFFFFF, 0.4)
    }

    /// Accent escurecido rumo ao preto (30%), preservando o alpha.
    pub fn accent_pressionado(accent: u32) -> u32 {
        mix_rgb(accent, 0x000000FF, 0.3)
    }

    /// Texto sobre o accent: fundo escuro sobre accent claro (marca),
    /// texto claro sobre accent escuro do SO — contraste por luminância.
    pub fn accent_on_accent(accent: u32) -> u32 {
        if luminancia_rgb(accent) >= 0.5 {
            BACKGROUND
        } else {
            TEXT_PRIMARY
        }
    }

    fn luminancia_rgb(rrggbbaa: u32) -> f64 {
        let canal = |shift: u32| -> f64 {
            let c = ((rrggbbaa >> shift) & 0xFF) as f64 / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * canal(24) + 0.7152 * canal(16) + 0.0722 * canal(8)
    }

    fn mix_rgb(origem: u32, destino: u32, fator: f32) -> u32 {
        let canal = |shift: u32| -> u32 {
            let a = ((origem >> shift) & 0xFF) as f32;
            let b = ((destino >> shift) & 0xFF) as f32;
            (a + (b - a) * fator).round().clamp(0.0, 255.0) as u32
        };
        (canal(24) << 24) | (canal(16) << 16) | (canal(8) << 8) | (origem & 0xFF)
    }
}

#[allow(dead_code)] // idem: contrato do CSS, uso cresce com as telas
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
    /// `--tl-radius-lg: 0.75rem`
    pub const RADIUS_LG: f32 = 12.0;
    /// `--tl-radius-md: 0.5rem`
    pub const RADIUS_MD: f32 = 8.0;
    /// `--tl-radius-none: 0`
    pub const RADIUS_NONE: f32 = 0.0;
    /// `--tl-radius-pill: 999px`
    pub const RADIUS_PILL: f32 = 999.0;
    /// `--tl-radius-sm: 0.25rem`
    pub const RADIUS_SM: f32 = 4.0;
    /// `--tl-radius-xl: 1rem`
    pub const RADIUS_XL: f32 = 16.0;
    /// `--tl-size-artist-hero: 27.5rem`
    pub const ARTIST_HERO: f32 = 440.0;
    /// `--tl-size-collection-hero: 30rem`
    pub const COLLECTION_HERO: f32 = 480.0;
    /// `--tl-size-compact-card: 4.5rem`
    pub const COMPACT_CARD: f32 = 72.0;
    /// `--tl-size-content-max: 93.75rem`
    pub const CONTENT_MAX: f32 = 1500.0;
    /// `--tl-size-context-menu: 17.5rem`
    pub const CONTEXT_MENU: f32 = 280.0;
    /// `--tl-size-control-height-desktop: 2rem`
    pub const CONTROL_HEIGHT_DESKTOP: f32 = 32.0;
    /// `--tl-size-control-height-mobile: 3rem`
    pub const CONTROL_HEIGHT_MOBILE: f32 = 48.0;
    /// `--tl-size-explore-chip: 2.875rem`
    pub const EXPLORE_CHIP: f32 = 46.0;
    /// `--tl-size-focus-ring: 3px`
    pub const FOCUS_RING: f32 = 3.0;
    /// `--tl-size-list-row-mobile: 4rem`
    pub const LIST_ROW_MOBILE: f32 = 64.0;
    /// `--tl-size-lyrics-panel: 35rem`
    pub const LYRICS_PANEL: f32 = 560.0;
    /// `--tl-size-mini-player: 4rem`
    pub const MINI_PLAYER: f32 = 64.0;
    /// `--tl-size-mobile-min-width: 22.5rem`
    pub const MOBILE_MIN_WIDTH: f32 = 360.0;
    /// `--tl-size-now-playing-cover: 35.75rem`
    pub const NOW_PLAYING_COVER: f32 = 572.0;
    /// `--tl-size-page-padding: 1.25rem`
    pub const PAGE_PADDING: f32 = 20.0;
    /// `--tl-size-player-action: 2rem`
    pub const PLAYER_ACTION: f32 = 32.0;
    /// `--tl-size-player-blur: 1.5rem`
    pub const PLAYER_BLUR: f32 = 24.0;
    /// Ícone único do transporte/volume/fila do player (24px).
    pub const PLAYER_ICON: f32 = 24.0;
    /// `--tl-size-queue-header: 3.5rem`
    pub const QUEUE_HEADER: f32 = 56.0;
    /// `--tl-size-queue-panel: 21.875rem`
    pub const QUEUE_PANEL: f32 = 350.0;
    /// `--tl-size-rail-collapsed: 4.5rem`
    pub const RAIL_COLLAPSED: f32 = 72.0;
    /// `--tl-size-search-top-hit: 10rem`
    pub const SEARCH_TOP_HIT: f32 = 160.0;
    /// `--tl-size-section-gap: 2.5rem`
    pub const SECTION_GAP: f32 = 40.0;
    /// `--tl-size-tab-bar: 3.5rem`
    pub const TAB_BAR: f32 = 56.0;
    /// `--tl-size-visualizer: 10rem`
    pub const VISUALIZER: f32 = 160.0;
    /// `--tl-size-window-min-height: 40rem`
    pub const WINDOW_MIN_HEIGHT: f32 = 640.0;
    /// `--tl-size-window-min-width: 60rem`
    pub const WINDOW_MIN_WIDTH: f32 = 960.0;
}

#[allow(dead_code)] // idem: contrato do CSS
pub mod space {
    /// `--tl-space-xxs: 0.125rem`
    pub const XXS: f32 = 2.0;
    /// `--tl-space-xs: 0.25rem`
    pub const XS: f32 = 4.0;
    /// `--tl-space-sm: 0.5rem`
    pub const SM: f32 = 8.0;
    /// `--tl-space-md: 0.75rem`
    pub const MD: f32 = 12.0;
    /// `--tl-space-lg: 1rem`
    pub const LG: f32 = 16.0;
    /// `--tl-space-xl: 1.5rem`
    pub const XL: f32 = 24.0;
    /// `--tl-space-xxl: 2rem`
    pub const XXL: f32 = 32.0;
    /// `--tl-space-xxxl: 3rem`
    pub const XXXL: f32 = 48.0;
    /// `--tl-space-4xl: 4rem`
    pub const FOUR_XL: f32 = 64.0;
    /// `--tl-space-gap: 2.5rem`
    pub const GAP: f32 = 40.0;
    /// `--tl-space-page: 1.25rem`
    pub const PAGE: f32 = 20.0;
    /// `--tl-space-none: 0`
    pub const NONE: f32 = 0.0;
}

#[cfg(test)]
mod tests {
    use super::{color, size, space};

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
        assert_eq!(color::ACCENT_BRIGHT, 0x99FFF7FF);
        assert_eq!(color::ACCENT_PRESSED, 0x3D8F88FF);
        assert_eq!(color::DANGER, 0xFF5A5FFF);
        assert_eq!(color::DISABLED_SURFACE, 0x242429FF);
        assert_eq!(color::DISABLED_TEXT, 0x787887FF);
        assert_eq!(color::FOCUS, 0x33FFEEFF);
        assert_eq!(color::GLASS, 0x66EBEBFF);
        assert_eq!(color::LYRICS_INACTIVE, 0xFFFFFF59);
        assert_eq!(color::OVERLAY_HOVER, 0xFFFFFF0F);
        assert_eq!(color::OVERLAY_PRESSED, 0xFFFFFF1F);
        assert_eq!(color::OVERLAY_SELECTED, 0xFFFFFF26);
        assert_eq!(color::QUALITY_HI_RES, 0xFFD432FF);
        assert_eq!(color::QUALITY_LOSSLESS, 0x33FFEEFF);
        assert_eq!(color::QUALITY_LOW, 0xE4E4E7FF);
        assert_eq!(color::QUALITY_MASTER, 0xFFD432FF);
        assert_eq!(color::SCRIM, 0x000000B3);
        assert_eq!(color::SURFACE_OVERLAY, 0x303036FF);
        assert_eq!(color::TOPBAR_TINT, 0x3A3A42FF);
        assert_eq!(color::PLAYER_TINT, 0x2E2E35FF);
        assert_eq!(color::ACCENT_TINT, 0x33FFEE1A);
        assert_eq!(color::QUALITY_HI_RES_TINT, 0xFFD4321A);
        assert_eq!(color::QUALITY_HI_RES_STROKE, 0xFFD43280);
        assert_eq!(color::QUALITY_LOSSLESS_TINT, 0x33FFEE1A);
        assert_eq!(color::QUALITY_LOSSLESS_STROKE, 0x33FFEE80);
        assert_eq!(color::QUALITY_LOW_TINT, 0xE4E4E71A);
        assert_eq!(color::QUALITY_LOW_STROKE, 0xE4E4E780);
        assert_eq!(color::QUALITY_MASTER_TINT, 0xFFD4321A);
        assert_eq!(color::QUALITY_MASTER_STROKE, 0xFFD43280);
        assert_eq!(size::RADIUS_LG, 12.0);
        assert_eq!(size::RADIUS_MD, 8.0);
        assert_eq!(size::RADIUS_NONE, 0.0);
        assert_eq!(size::RADIUS_PILL, 999.0);
        assert_eq!(size::RADIUS_SM, 4.0);
        assert_eq!(size::RADIUS_XL, 16.0);
        assert_eq!(size::ARTIST_HERO, 440.0);
        assert_eq!(size::COLLECTION_HERO, 480.0);
        assert_eq!(size::COMPACT_CARD, 72.0);
        assert_eq!(size::CONTENT_MAX, 1500.0);
        assert_eq!(size::CONTEXT_MENU, 280.0);
        assert_eq!(size::CONTROL_HEIGHT_DESKTOP, 32.0);
        assert_eq!(size::CONTROL_HEIGHT_MOBILE, 48.0);
        assert_eq!(size::EXPLORE_CHIP, 46.0);
        assert_eq!(size::FOCUS_RING, 3.0);
        assert_eq!(size::LIST_ROW_MOBILE, 64.0);
        assert_eq!(size::LYRICS_PANEL, 560.0);
        assert_eq!(size::MINI_PLAYER, 64.0);
        assert_eq!(size::MOBILE_MIN_WIDTH, 360.0);
        assert_eq!(size::NOW_PLAYING_COVER, 572.0);
        assert_eq!(size::PAGE_PADDING, 20.0);
        assert_eq!(size::PLAYER_ACTION, 32.0);
        assert_eq!(size::PLAYER_BLUR, 24.0);
        assert_eq!(size::PLAYER_ICON, 24.0);
        assert_eq!(size::QUEUE_HEADER, 56.0);
        assert_eq!(size::QUEUE_PANEL, 350.0);
        assert_eq!(size::RAIL_COLLAPSED, 72.0);
        assert_eq!(size::SEARCH_TOP_HIT, 160.0);
        assert_eq!(size::SECTION_GAP, 40.0);
        assert_eq!(size::TAB_BAR, 56.0);
        assert_eq!(size::VISUALIZER, 160.0);
        assert_eq!(size::WINDOW_MIN_HEIGHT, 640.0);
        assert_eq!(size::WINDOW_MIN_WIDTH, 960.0);
        assert_eq!(space::XXS, 2.0);
        assert_eq!(space::XS, 4.0);
        assert_eq!(space::SM, 8.0);
        assert_eq!(space::MD, 12.0);
        assert_eq!(space::LG, 16.0);
        assert_eq!(space::XL, 24.0);
        assert_eq!(space::XXL, 32.0);
        assert_eq!(space::XXXL, 48.0);
        assert_eq!(space::FOUR_XL, 64.0);
        assert_eq!(space::GAP, 40.0);
        assert_eq!(space::PAGE, 20.0);
        assert_eq!(space::NONE, 0.0);
    }
}
