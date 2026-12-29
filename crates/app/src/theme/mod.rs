pub mod native;
pub mod tokens;

use std::borrow::Cow;

use gpui_kit::component::{Theme, ThemeConfig, ThemeMode};
use gpui_kit::{App, AssetSource, Result, SharedString};

const EMBEDDED_FONTS: [&[u8]; 4] = [
    include_bytes!("../../assets/fonts/Geist-Regular.ttf"),
    include_bytes!("../../assets/fonts/Geist-Medium.ttf"),
    include_bytes!("../../assets/fonts/Geist-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/Geist-Bold.ttf"),
];

fn hex(c: u32) -> SharedString {
    format!("#{c:08x}").into()
}

/// Tema nativo global: a foto do SO e se o accent dela está ligado.
/// Lido a cada frame pelos pontos de accent da shell via
/// [`accent_or_brand`]; `observe_global` redesenha quando muda.
#[derive(Debug, Clone, Copy)]
pub struct NativeTheme {
    pub snapshot: native::NativeSnapshot,
    pub accent_enabled: bool,
}

impl gpui_kit::Global for NativeTheme {}

/// Accent efetivo neste instante: o do SO (via global) quando ligado e
/// disponível, senão o da marca. Sem global registrado, marca.
pub fn accent_or_brand(cx: &App) -> u32 {
    match cx.try_global::<NativeTheme>() {
        Some(tema) if tema.accent_enabled => tema.snapshot.accent_or_brand(),
        _ => tokens::color::ACCENT,
    }
}

fn config_com_accent(accent: u32) -> std::rc::Rc<ThemeConfig> {
    let mut config = ThemeConfig::default();
    config.name = "Talune Dark".into();
    config.mode = ThemeMode::Dark;
    config.font_family = Some("Geist".into());
    config.font_size = Some(14.0);
    config.radius = Some(tokens::size::RADIUS_ART as usize);
    let colors = &mut config.colors;
    colors.background = Some(hex(tokens::color::BACKGROUND));
    colors.foreground = Some(hex(tokens::color::TEXT_PRIMARY));
    colors.muted_foreground = Some(hex(tokens::color::TEXT_MUTED));
    colors.muted = Some(hex(tokens::color::SURFACE));
    colors.border = Some(hex(tokens::color::BORDER));
    colors.primary = Some(hex(accent));
    colors.primary_foreground = Some(hex(tokens::color::accent_on_accent(accent)));
    colors.secondary = Some(hex(tokens::color::SURFACE_RAISED));
    colors.accent = Some(hex(tokens::color::SURFACE_RAISED));
    colors.accent_foreground = Some(hex(tokens::color::TEXT_PRIMARY));
    std::rc::Rc::new(config)
}

fn reaplicar(cx: &mut App) {
    let config = config_com_accent(accent_or_brand(cx));
    Theme::update(cx, |theme| theme.apply_config(&config));
}

/// Liga/desliga o accent do SO: atualiza o global e reaplica o tema.
/// Chamado pela linha de Ajustes a cada alternância.
pub fn set_accent_enabled(cx: &mut App, enabled: bool) {
    let mut tema = cx
        .try_global::<NativeTheme>()
        .copied()
        .unwrap_or(NativeTheme {
            snapshot: native::NativeSnapshot::SEM_FONTE,
            accent_enabled: false,
        });
    tema.accent_enabled = enabled;
    cx.set_global(tema);
    reaplicar(cx);
}

/// Grava uma foto nova do SO (watcher/appearance) mantendo o liga/desliga.
pub fn atualizar_snapshot(cx: &mut App, snapshot: native::NativeSnapshot) {
    let mut tema = cx
        .try_global::<NativeTheme>()
        .copied()
        .unwrap_or(NativeTheme {
            snapshot: native::NativeSnapshot::SEM_FONTE,
            accent_enabled: false,
        });
    tema.snapshot = snapshot;
    cx.set_global(tema);
    reaplicar(cx);
}

/// Aparência de fundo da janela para o modo transparência (o mesmo
/// mapeamento da abertura em `main.rs`), para o toggle reaplicar na hora.
pub fn background_appearance(transparencia: bool) -> gpui_kit::WindowBackgroundAppearance {
    if !transparencia {
        return gpui_kit::WindowBackgroundAppearance::Opaque;
    }
    if cfg!(target_os = "macos") {
        gpui_kit::WindowBackgroundAppearance::Blurred
    } else if cfg!(target_os = "windows") {
        gpui_kit::WindowBackgroundAppearance::MicaBackdrop
    } else {
        gpui_kit::WindowBackgroundAppearance::Opaque
    }
}

/// Registra a Geist e aplica o tema escuro do Talune.
/// Deve rodar depois de `gpui_kit::init` e antes de abrir qualquer janela.
pub fn init(cx: &mut App, snapshot: native::NativeSnapshot, accent_enabled: bool) {
    cx.text_system()
        .add_fonts(EMBEDDED_FONTS.iter().copied().map(Cow::Borrowed).collect())
        .expect("falha ao registrar a fonte Geist");

    cx.set_global(NativeTheme {
        snapshot,
        accent_enabled,
    });
    reaplicar(cx);
}

#[cfg(test)]
mod tests {
    #[test]
    fn font_family_is_geist() {
        let data = include_bytes!("../../assets/fonts/Geist-Regular.ttf");
        let face = ttf_parser::Face::parse(data, 0).expect("TTF Geist válido");
        let name = face
            .names()
            .into_iter()
            .find(|n| n.name_id == ttf_parser::name_id::FAMILY)
            .and_then(|n| n.to_string())
            .expect("família presente");
        assert_eq!(name, "Geist");
    }

    /// Todo ícone nomeado no código (`icon("bx-…")` na shell/ui) precisa
    /// do arquivo em `assets/icons/`: sem ele, o carregador loga
    /// "could not find asset" a cada repaint e o glifo sai quebrado.
    #[test]
    fn todo_icone_usado_esta_embarcado() {
        const USADOS: &[&str] = &[
            "bx-album-covers",
            "bx-bell",
            "bx-captions",
            "bx-chevron-down",
            "bx-chevron-left",
            "bx-chevron-right",
            "bx-cog",
            "bx-collapse",
            "bx-dots-horizontal",
            "bx-enter",
            "bx-expand",
            "bx-folder",
            "bx-folder-plus",
            "bx-globe",
            "bx-heart",
            "bx-heart-filled",
            "bx-history",
            "bx-list-music",
            "bx-menu",
            "bx-microphone-alt-2",
            "bx-minus",
            "bx-music",
            "bx-pause",
            "bx-play",
            "bx-plus",
            "bx-queue",
            "bx-repeat",
            "bx-search",
            "bx-shuffle",
            "bx-skip-next",
            "bx-skip-previous",
            "bx-speaker",
            "bx-volume-full",
            "bx-volume-mute",
        ];
        for nome in USADOS {
            let path = format!("talune/icons/{nome}.svg");
            assert!(
                super::AppFiles::get(&path).is_some(),
                "ícone usado sem arquivo embarcado: {path}"
            );
        }
    }
}

/// Ícones próprios em `assets/icons/*.svg`, servidos como
/// `talune/icons/<nome>.svg`; o resto delega aos assets do kit.
#[derive(rust_embed::RustEmbed)]
#[folder = "assets"]
#[include = "icons/*.svg"]
#[prefix = "talune/"]
struct AppFiles;

pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path.is_empty() {
            return Ok(None);
        }
        if let Some(file) = AppFiles::get(path) {
            return Ok(Some(file.data));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = gpui_kit::assets::Assets.list(path)?;
        paths.extend(AppFiles::iter().filter_map(|p| p.starts_with(path).then(|| p.into())));
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}
