//! Accent e modo escuro/claro do sistema operacional, lidos direto de
//! cada fonte (portal/kdeglobals no Linux, UISettings no Windows,
//! NSColor no macOS).
//!
//! `snapshot()` nunca falha: sem fonte legível no SO, devolve
//! [`NativeSnapshot::SEM_FONTE`] (escuro, sem accent — o chamador cai
//! para o accent da marca). Os parsers são puros e testados por fonte;
//! a leitura real por plataforma é best-effort dentro de cada `cfg`.

/// Foto do tema nativo: modo escuro e cor de destaque do SO.
/// `accent` é `RRGGBBAA` (mesmo formato dos tokens); `None` = sem fonte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativeSnapshot {
    pub dark: bool,
    pub accent: Option<u32>,
}

impl NativeSnapshot {
    /// Sem fonte no SO: mantém o tema escuro da marca, sem accent do SO.
    pub const SEM_FONTE: Self = Self {
        dark: true,
        accent: None,
    };

    /// Accent efetivo: o do SO quando existe, senão o da marca.
    pub fn accent_or_brand(self) -> u32 {
        self.accent.unwrap_or(crate::theme::tokens::color::ACCENT)
    }
}

fn rgb_de_frac(r: f64, g: f64, b: f64) -> u32 {
    let canal = |v: f64| -> u32 { (v.clamp(0.0, 1.0) * 255.0).round() as u32 };
    (canal(r) << 24) | (canal(g) << 16) | (canal(b) << 8) | 0xFF
}

/// Portal do freedesktop (`org.freedesktop.appearance`): `color-scheme`
/// 2 = escuro, 1 = claro, 0 = sem preferência; accent em frações 0..1.
pub fn parse_portal(color_scheme: u32, accent: Option<(f64, f64, f64)>) -> NativeSnapshot {
    NativeSnapshot {
        dark: color_scheme == 2,
        accent: accent.map(|(r, g, b)| rgb_de_frac(r, g, b)),
    }
}

/// `kdeglobals`: procura `ColorScheme=` (ex.: BreezeDark); escuro se o
/// nome contém "dark". Sem a chave, `None` (sem fonte).
pub fn parse_kdeglobals(texto: &str) -> Option<NativeSnapshot> {
    for linha in texto.lines() {
        if let Some(valor) = linha.trim().strip_prefix("ColorScheme=") {
            let dark = valor.trim().to_ascii_lowercase().contains("dark");
            return Some(NativeSnapshot { dark, accent: None });
        }
    }
    None
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn luminancia_relativa(aarrggbb: u32) -> f64 {
    let canal = |shift: u32| -> f64 {
        let c = ((aarrggbb >> shift) & 0xFF) as f64 / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * canal(16) + 0.7152 * canal(8) + 0.0722 * canal(0)
}

/// Windows UISettings: accent e foreground em `AARRGGBB` (WinRT). O tema
/// é escuro quando o foreground do sistema é claro (luminância alta);
/// accent totalmente transparente é tratado como sem fonte.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn parse_windows(accent_aarrggbb: u32, foreground_aarrggbb: u32) -> NativeSnapshot {
    let accent = if accent_aarrggbb & 0xFF00_0000 == 0 {
        None
    } else {
        let rgb = ((accent_aarrggbb & 0x00FF_0000) << 8)
            | ((accent_aarrggbb & 0x0000_FF00) << 8)
            | ((accent_aarrggbb & 0x0000_00FF) << 8);
        Some(rgb | 0xFF)
    };
    NativeSnapshot {
        dark: luminancia_relativa(foreground_aarrggbb) >= 0.5,
        accent,
    }
}

/// macOS: `AppleInterfaceStyle` = "Dark" e accent do `NSColor` do sistema
/// em frações 0..1 (a leitura real preenche o que `defaults` expõe).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn parse_macos(
    interface_style: Option<&str>,
    accent: Option<(f64, f64, f64)>,
) -> NativeSnapshot {
    NativeSnapshot {
        dark: interface_style == Some("Dark"),
        accent: accent.map(|(r, g, b)| rgb_de_frac(r, g, b)),
    }
}

/// Decisão pura de `snapshot()`: leitura presente vale como está;
/// ausente (sem fonte) cai para [`NativeSnapshot::SEM_FONTE`].
fn resolver(leitura: Option<NativeSnapshot>) -> NativeSnapshot {
    leitura.unwrap_or(NativeSnapshot::SEM_FONTE)
}

/// Foto atual do tema nativo. Nunca falha: qualquer erro de leitura cai
/// em [`NativeSnapshot::SEM_FONTE`] (marca escura, accent da marca).
pub fn snapshot() -> NativeSnapshot {
    #[cfg(target_os = "linux")]
    let leitura = snapshot_linux();
    #[cfg(target_os = "macos")]
    let leitura = snapshot_macos();
    #[cfg(target_os = "windows")]
    let leitura = snapshot_windows();
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    let leitura = None;
    resolver(leitura)
}

#[cfg(target_os = "windows")]
fn snapshot_windows() -> Option<NativeSnapshot> {
    use windows::UI::ViewManagement::{UIColorType, UISettings};
    let settings = UISettings::new().ok()?;
    let accent = settings.GetColorValue(UIColorType::Accent).ok()?;
    let foreground = settings.GetColorValue(UIColorType::Foreground).ok()?;
    let empacotar = |c: windows::UI::Color| -> u32 {
        ((c.A as u32) << 24) | ((c.R as u32) << 16) | ((c.G as u32) << 8) | (c.B as u32)
    };
    Some(parse_windows(empacotar(accent), empacotar(foreground)))
}

#[cfg(target_os = "linux")]
fn snapshot_linux() -> Option<NativeSnapshot> {
    if let Some(snap) = snapshot_portal() {
        return Some(snap);
    }
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config"))
        })?;
    let texto = std::fs::read_to_string(config.join("kdeglobals")).ok()?;
    parse_kdeglobals(&texto)
}

#[cfg(target_os = "linux")]
fn snapshot_portal() -> Option<NativeSnapshot> {
    use dbus::arg::{RefArg, Variant};
    let conn = dbus::ffidisp::Connection::new_session().ok()?;
    let ler = |chave: &str| -> Option<Variant<Box<dyn RefArg>>> {
        let msg = dbus::Message::new_method_call(
            "org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Settings",
            "Read",
        )
        .ok()?
        .append2("org.freedesktop.appearance", chave);
        let resposta = conn.send_with_reply_and_block(msg, 1000).ok()?;
        resposta.get1::<Variant<Box<dyn RefArg>>>()
    };
    let scheme = ler("color-scheme")
        .and_then(|v| v.0.as_u64().map(|n| n as u32))
        .unwrap_or(0);
    let accent = ler("accent-color").and_then(|v| {
        let valores: Vec<f64> = v.0.as_iter()?.filter_map(|item| item.as_f64()).collect();
        if valores.len() == 3 {
            Some((valores[0], valores[1], valores[2]))
        } else {
            None
        }
    });
    // Sem portal nenhum dos dois lê: sem fonte.
    if scheme == 0 && accent.is_none() {
        return None;
    }
    Some(parse_portal(scheme, accent))
}

#[cfg(target_os = "macos")]
fn snapshot_macos() -> Option<NativeSnapshot> {
    let estilo = std::process::Command::new("defaults")
        .args(["read", "-g", "AppleInterfaceStyle"])
        .output()
        .ok()
        .filter(|saida| saida.status.success())
        .map(|saida| String::from_utf8_lossy(&saida.stdout).trim().to_string());
    // Sem a chave, o sistema está claro — o mesmo que `parse_macos(None, _)`
    // decide; por isso o retorno é sempre `Some` no macOS.
    Some(parse_macos(estilo.as_deref(), accent_macos()))
}

/// Accent do sistema via `NSColor.controlAccentColor` em RGB de aparelho.
#[cfg(target_os = "macos")]
fn accent_macos() -> Option<(f64, f64, f64)> {
    use objc2_app_kit::{NSColor, NSColorSpace};
    // SAFETY: ObjC — controlAccentColor sempre devolve uma cor válida e
    // os componentes são lidos após converter para RGB de aparelho.
    unsafe {
        let accent = NSColor::controlAccentColor();
        let rgb = accent.colorUsingColorSpace(&NSColorSpace::deviceRGBColorSpace())?;
        Some((
            rgb.redComponent() as f64,
            rgb.greenComponent() as f64,
            rgb.blueComponent() as f64,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::tokens::color;

    #[test]
    fn native_snapshot_sem_fonte_cai_para_brand() {
        // `snapshot()` decide via `resolver` (puro): sem leitura, o
        // fallback é escuro, sem accent, e o accent efetivo é o da marca.
        let snap = resolver(None);
        assert_eq!(snap, NativeSnapshot::SEM_FONTE);
        assert!(snap.dark);
        assert_eq!(snap.accent, None);
        assert_eq!(snap.accent_or_brand(), color::ACCENT);
        assert_eq!(snap.accent_or_brand(), 0x33FFEEFF);
        // Com leitura, ela vale como está, sem tocar no fallback.
        let lido = NativeSnapshot {
            dark: false,
            accent: Some(0x112233FF),
        };
        assert_eq!(resolver(Some(lido)), lido);
    }

    #[test]
    fn portal_dark_com_accent() {
        let snap = parse_portal(2, Some((1.0, 0.5, 0.0)));
        assert!(snap.dark);
        assert_eq!(snap.accent, Some(0xFF8000FF));
    }

    #[test]
    fn portal_light_sem_accent() {
        let snap = parse_portal(1, None);
        assert!(!snap.dark);
        assert_eq!(snap.accent, None);
        assert_eq!(snap.accent_or_brand(), color::ACCENT);
    }

    #[test]
    fn portal_sem_preferencia_fica_claro_sem_accent() {
        let snap = parse_portal(0, None);
        assert!(!snap.dark);
        assert_eq!(snap.accent, None);
    }

    #[test]
    fn kdeglobals_dark() {
        let texto = "[General]\nColorScheme=BreezeDark\n";
        let snap = parse_kdeglobals(texto).expect("ColorScheme presente");
        assert!(snap.dark);
        assert_eq!(snap.accent, None);
    }

    #[test]
    fn kdeglobals_light() {
        let texto = "[General]\nColorScheme=Breeze\n";
        let snap = parse_kdeglobals(texto).expect("ColorScheme presente");
        assert!(!snap.dark);
    }

    #[test]
    fn kdeglobals_sem_colorscheme_eh_none() {
        assert_eq!(parse_kdeglobals("[General]\nTheme=Foo\n"), None);
        assert_eq!(parse_kdeglobals(""), None);
    }

    #[test]
    fn windows_accent_e_luminancia_do_foreground() {
        // Accent WinRT AARRGGBB azul; foreground claro => tema escuro.
        let snap = parse_windows(0xFF0000FF, 0xFFFFFFFF);
        assert!(snap.dark);
        assert_eq!(snap.accent, Some(0x0000FFFF));
        // Foreground escuro => tema claro.
        let snap = parse_windows(0xFF112233, 0xFF000000);
        assert!(!snap.dark);
        assert_eq!(snap.accent, Some(0x112233FF));
    }

    #[test]
    fn windows_accent_transparente_eh_none() {
        let snap = parse_windows(0x00000000, 0xFFFFFFFF);
        assert_eq!(snap.accent, None);
    }

    #[test]
    fn macos_dark_com_accent() {
        let snap = parse_macos(Some("Dark"), Some((0.0, 0.5, 1.0)));
        assert!(snap.dark);
        assert_eq!(snap.accent, Some(0x0080FFFF));
    }

    #[test]
    fn macos_sem_dark_sem_accent() {
        let snap = parse_macos(None, None);
        assert!(!snap.dark);
        assert_eq!(snap.accent, None);
        let snap = parse_macos(Some("Light"), None);
        assert!(!snap.dark);
    }

    #[test]
    fn accent_derivados_preservam_alpha() {
        let accent = 0x3366CC80u32;
        let tint = color::accent_tint(accent);
        assert_eq!(tint, 0x3366CC1A);
        // Valores exatos: direção certa (brilhante sobe, pressionado
        // desce cada canal) e alpha preservado nos dois sentidos.
        assert_eq!(color::accent_brilhante(accent), 0x85A3E080);
        assert_eq!(color::accent_pressionado(accent), 0x24478F80);
        // Sobre o accent da marca, o tint reproduz o token do CSS.
        assert_eq!(color::accent_tint(color::ACCENT), color::ACCENT_TINT);
        // Texto sobre o accent: marca (clara) mantém o fundo escuro;
        // accent escuro do SO ganha texto claro.
        assert_eq!(color::accent_on_accent(color::ACCENT), color::BACKGROUND);
        assert_eq!(color::accent_on_accent(0x000080FF), color::TEXT_PRIMARY);
        assert_eq!(color::accent_on_accent(0xFFFFFFFF), color::BACKGROUND);
    }
}
