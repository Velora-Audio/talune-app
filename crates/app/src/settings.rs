//! Configurações do usuário persistidas em `settings.json`.
//!
//! Arquivo ausente ou corrompido cai para os padrões, sem panic e sem
//! apagar o arquivo — a próxima gravação consciente o substitui.

use serde::{Deserialize, Serialize};
use talune_platform::paths::AppDirs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Locale {
    #[default]
    #[serde(rename = "pt-BR")]
    PtBr,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "es")]
    Es,
}

impl Locale {
    /// Tag de idioma dos pedidos ao TIDAL (`ll_CC`), consumido pelo
    /// `TidalApi::set_locale` — sem ele a home volta em en_US sempre.
    pub fn api_tag(&self) -> &'static str {
        match self {
            Locale::PtBr => "pt_BR",
            Locale::En => "en_US",
            Locale::Es => "es_ES",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub prefer_discrete_gpu: bool,
    pub locale: Locale,
    pub ui_scale: f32,
    /// Qualidade pedida: "low" | "lossless" | "hi_res" (default lossless).
    #[serde(default = "default_quality")]
    pub quality: String,
    /// Crossfade entre faixas, em segundos (0 = desligado).
    #[serde(default)]
    pub crossfade_secs: u8,
    /// Filtrar conteúdo explícito e de IA.
    #[serde(default)]
    pub filter_explicit: bool,
    /// Sidebar recolhida (só ícones, 72px) — preferência da F5.
    #[serde(default)]
    pub sidebar_recolhida: bool,
    /// Capas animadas (clipe `videoCover` em loop sobre a capa grande).
    #[serde(default = "default_true")]
    pub animated_covers: bool,
    /// Modo do tocador: "compacta" (barra fixa) ou "completa" (pill
    /// flutuante), como o `modoTocador` do bkp.
    #[serde(default = "default_player_mode")]
    pub player_mode: String,
    /// Selo de qualidade na barra/pill.
    #[serde(default = "default_true")]
    pub quality_badge: bool,
    /// Transparência das superfícies (sidebar/barra/pill).
    #[serde(default)]
    pub transparency: bool,
    /// Dispositivo de saída de áudio (`"default"` ou id `hw:` do
    /// `audio_out::devices()`).
    #[serde(default = "default_audio_device")]
    pub audio_device: String,
    /// Playlists fixadas no topo da lista da sidebar (uuids, em ordem).
    #[serde(default)]
    pub pinned_playlists: Vec<String>,
    /// Scrobble no last.fm (desligado por padrão: exige chave da API).
    #[serde(default)]
    pub lastfm_enabled: bool,
    /// Chave pública da API last.fm (o segredo fica só no cofre).
    #[serde(default)]
    pub lastfm_key: String,
    /// Última faixa exibida na barra (restaura sem depender do engine).
    #[serde(default)]
    pub last_track: Option<LastTrack>,
    /// Geometria salva da janela (tamanho/posição/maximizado), como o
    /// window-state do Tauri; posição só volta onde o compositor a expõe.
    #[serde(default)]
    pub window_state: Option<JanelaEstado>,
    /// Teto do cache em disco das capas animadas, em GB (1 GB por
    /// padrão); 0 cai no sem-limite (nunca evicta).
    #[serde(default = "default_cover_cache_max_gb")]
    pub cover_cache_max_gb: f64,
    /// Sem limite de disco para o cache das capas animadas: ligado,
    /// nunca evicta.
    #[serde(default)]
    pub cover_cache_unlimited: bool,
    /// Accent do sistema operacional no lugar do da marca (desligado
    /// por padrão: a marca é o contrato visual).
    #[serde(default)]
    pub accent_system: bool,
    /// Fechar a janela esconde (minimiza) para a bandeja em vez de sair
    /// (desligado por padrão: fechar sai do app).
    #[serde(default)]
    pub fechar_para_bandeja: bool,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LastTrack {
    pub id: u64,
    pub title: String,
    pub artist: String,
    pub duration_secs: u32,
    pub cover: Option<String>,
    pub album_id: Option<u64>,
    pub album_title: String,
    pub artist_ids: Vec<u64>,
    pub context: String,
}

/// Geometria persistida da janela entre sessões.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct JanelaEstado {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub maximizada: bool,
}

fn default_player_mode() -> String {
    "compacta".into()
}

fn default_audio_device() -> String {
    "default".into()
}

fn default_true() -> bool {
    true
}

fn default_quality() -> String {
    "lossless".into()
}

fn default_cover_cache_max_gb() -> f64 {
    1.0
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            prefer_discrete_gpu: true,
            locale: Locale::default(),
            ui_scale: 1.0,
            quality: default_quality(),
            crossfade_secs: 0,
            filter_explicit: false,
            sidebar_recolhida: false,
            animated_covers: true,
            player_mode: "compacta".into(),
            quality_badge: true,
            transparency: false,
            lastfm_enabled: false,
            lastfm_key: String::new(),
            audio_device: "default".into(),
            pinned_playlists: Vec::new(),
            last_track: None,
            window_state: None,
            cover_cache_max_gb: default_cover_cache_max_gb(),
            cover_cache_unlimited: false,
            accent_system: false,
            fechar_para_bandeja: false,
        }
    }
}

impl Settings {
    pub fn load(dirs: &AppDirs) -> Settings {
        let path = dirs.config.join("settings.json");
        let Ok(text) = std::fs::read_to_string(&path) else {
            return Settings::default();
        };
        serde_json::from_str(&text).unwrap_or_else(|_| {
            log::warn!("settings.json ilegível; usando padrões (arquivo preservado)");
            Settings::default()
        })
    }

    /// Grava as configurações (a página Ajustes grava ao alternar).
    pub fn save(&self, dirs: &AppDirs) -> std::io::Result<()> {
        std::fs::create_dir_all(&dirs.config)?;
        let tmp = dirs.config.join("settings.json.tmp");
        let text = serde_json::to_string_pretty(self).expect("settings serializável");
        std::fs::write(&tmp, text)?;
        // Força o arquivo ao disco antes do rename: queda de energia no meio
        // não deixa settings.json vazio pela metade.
        std::fs::File::open(&tmp)?.sync_all()?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))?;
        }
        std::fs::rename(&tmp, dirs.config.join("settings.json"))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use talune_platform::paths::AppDirs;

    use super::{Locale, Settings};

    #[test]
    fn roundtrip_preserves_values() {
        let dir = tempfile::tempdir().unwrap();
        let dirs = AppDirs::under(dir.path());
        let settings = Settings {
            prefer_discrete_gpu: false,
            locale: Locale::En,
            ui_scale: 1.25,
            ..Settings::default()
        };

        settings.save(&dirs).unwrap();

        assert!(dirs.config.join("settings.json").is_file());
        assert_eq!(Settings::load(&dirs), settings);
    }

    #[test]
    fn missing_file_yields_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let dirs = AppDirs::under(dir.path());

        let settings = Settings::load(&dirs);

        assert!(settings.prefer_discrete_gpu);
        assert_eq!(settings.locale, Locale::PtBr);
        assert_eq!(settings.ui_scale, 1.0);
    }

    #[test]
    fn corrupt_json_yields_defaults_and_keeps_file() {
        let dir = tempfile::tempdir().unwrap();
        let dirs = AppDirs::under(dir.path());
        fs::create_dir_all(&dirs.config).unwrap();
        let path = dirs.config.join("settings.json");
        fs::write(&path, "{isto nao e json").unwrap();

        assert_eq!(Settings::load(&dirs), Settings::default());
        // O arquivo corrompido fica como está: nada de apagar às cegas.
        assert_eq!(fs::read_to_string(&path).unwrap(), "{isto nao e json");
    }

    #[test]
    fn partial_json_fills_missing_fields_with_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let dirs = AppDirs::under(dir.path());
        fs::create_dir_all(&dirs.config).unwrap();
        fs::write(dirs.config.join("settings.json"), r#"{"locale":"es"}"#).unwrap();

        let settings = Settings::load(&dirs);

        assert_eq!(settings.locale, Locale::Es);
        assert!(settings.prefer_discrete_gpu);
        assert_eq!(settings.ui_scale, 1.0);
    }

    #[test]
    fn accent_system_roundtrip_preserva_valor() {
        let dir = tempfile::tempdir().unwrap();
        let dirs = AppDirs::under(dir.path());
        let settings = Settings {
            accent_system: true,
            ..Settings::default()
        };

        settings.save(&dirs).unwrap();

        assert_eq!(Settings::load(&dirs), settings);
        assert!(Settings::load(&dirs).accent_system);
    }

    #[test]
    fn accent_system_default_false_em_json_antigo() {
        let dir = tempfile::tempdir().unwrap();
        let dirs = AppDirs::under(dir.path());
        fs::create_dir_all(&dirs.config).unwrap();
        fs::write(dirs.config.join("settings.json"), r#"{"locale":"es"}"#).unwrap();

        let settings = Settings::load(&dirs);

        assert!(!settings.accent_system);
        assert!(!Settings::default().accent_system);
    }

    #[test]
    fn fechar_para_bandeja_roundtrip_preserva_valor() {
        let dir = tempfile::tempdir().unwrap();
        let dirs = AppDirs::under(dir.path());
        let settings = Settings {
            fechar_para_bandeja: true,
            ..Settings::default()
        };

        settings.save(&dirs).unwrap();

        assert_eq!(Settings::load(&dirs), settings);
        assert!(Settings::load(&dirs).fechar_para_bandeja);
    }

    #[test]
    fn fechar_para_bandeja_default_false_em_json_antigo() {
        let dir = tempfile::tempdir().unwrap();
        let dirs = AppDirs::under(dir.path());
        fs::create_dir_all(&dirs.config).unwrap();
        fs::write(dirs.config.join("settings.json"), r#"{"locale":"es"}"#).unwrap();

        let settings = Settings::load(&dirs);

        assert!(!settings.fechar_para_bandeja);
        assert!(!Settings::default().fechar_para_bandeja);
    }

    #[test]
    fn cover_cache_defaults_to_1gb_limited() {
        let settings = Settings::default();

        assert_eq!(settings.cover_cache_max_gb, 1.0);
        assert!(!settings.cover_cache_unlimited);
    }

    #[test]
    fn cover_cache_roundtrip_preserves_values() {
        let dir = tempfile::tempdir().unwrap();
        let dirs = AppDirs::under(dir.path());
        let settings = Settings {
            cover_cache_max_gb: 0.5,
            cover_cache_unlimited: true,
            ..Settings::default()
        };

        settings.save(&dirs).unwrap();

        assert_eq!(Settings::load(&dirs), settings);
    }

    #[cfg(unix)]
    #[test]
    fn saved_file_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let dirs = AppDirs::under(dir.path());

        Settings::default().save(&dirs).unwrap();

        let mode = fs::metadata(dirs.config.join("settings.json"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}
