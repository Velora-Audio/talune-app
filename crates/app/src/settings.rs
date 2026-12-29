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

/// Diz se o SO expõe cor de destaque do sistema utilizável: no Linux
/// não há fonte confiável, então a linha de Ajustes fica escondida lá.
pub fn accent_system_supported() -> bool {
    !cfg!(target_os = "linux")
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
            window_state: None,
            cover_cache_max_gb: default_cover_cache_max_gb(),
            cover_cache_unlimited: false,
            accent_system: false,
            fechar_para_bandeja: false,
        }
    }
}

impl Settings {
    /// As settings fora do bootstrap como linhas `(chave, valor)` para o
    /// banco da conta (migração 12): cada valor é o JSON do campo, como
    /// no `settings.json`. O bootstrap do aparelho (`prefer_discrete_gpu`,
    /// `locale`, `ui_scale`, `window_state`) fica só no JSON e nunca vira
    /// linha — é dele que o app abre antes de qualquer login.
    pub fn to_kv_rows(&self) -> Vec<(String, String)> {
        fn linha(chave: &str, valor: impl serde::Serialize) -> (String, String) {
            (
                chave.to_string(),
                serde_json::to_string(&valor).unwrap_or_default(),
            )
        }
        vec![
            linha("quality", &self.quality),
            linha("crossfade_secs", self.crossfade_secs),
            linha("filter_explicit", self.filter_explicit),
            linha("sidebar_recolhida", self.sidebar_recolhida),
            linha("animated_covers", self.animated_covers),
            linha("player_mode", &self.player_mode),
            linha("quality_badge", self.quality_badge),
            linha("transparency", self.transparency),
            linha("audio_device", &self.audio_device),
            linha("pinned_playlists", &self.pinned_playlists),
            linha("lastfm_enabled", self.lastfm_enabled),
            linha("lastfm_key", &self.lastfm_key),
            linha("cover_cache_max_gb", self.cover_cache_max_gb),
            linha("cover_cache_unlimited", self.cover_cache_unlimited),
            linha("accent_system", self.accent_system),
            linha("fechar_para_bandeja", self.fechar_para_bandeja),
        ]
    }

    /// Aplica as linhas do banco sobre as settings correntes; chave
    /// desconhecida ou valor ilegível é ignorada (linha de versão mais
    /// nova ou corrompida não derruba o boot).
    pub fn apply_kv_rows(&mut self, rows: &[(String, String)]) {
        for (chave, valor) in rows {
            match chave.as_str() {
                "quality" => {
                    if let Ok(v) = serde_json::from_str(valor) {
                        self.quality = v;
                    }
                }
                "crossfade_secs" => {
                    if let Ok(v) = serde_json::from_str(valor) {
                        self.crossfade_secs = v;
                    }
                }
                "filter_explicit" => {
                    if let Ok(v) = serde_json::from_str(valor) {
                        self.filter_explicit = v;
                    }
                }
                "sidebar_recolhida" => {
                    if let Ok(v) = serde_json::from_str(valor) {
                        self.sidebar_recolhida = v;
                    }
                }
                "animated_covers" => {
                    if let Ok(v) = serde_json::from_str(valor) {
                        self.animated_covers = v;
                    }
                }
                "player_mode" => {
                    if let Ok(v) = serde_json::from_str(valor) {
                        self.player_mode = v;
                    }
                }
                "quality_badge" => {
                    if let Ok(v) = serde_json::from_str(valor) {
                        self.quality_badge = v;
                    }
                }
                "transparency" => {
                    if let Ok(v) = serde_json::from_str(valor) {
                        self.transparency = v;
                    }
                }
                "audio_device" => {
                    if let Ok(v) = serde_json::from_str(valor) {
                        self.audio_device = v;
                    }
                }
                "pinned_playlists" => {
                    if let Ok(v) = serde_json::from_str(valor) {
                        self.pinned_playlists = v;
                    }
                }
                "lastfm_enabled" => {
                    if let Ok(v) = serde_json::from_str(valor) {
                        self.lastfm_enabled = v;
                    }
                }
                "lastfm_key" => {
                    if let Ok(v) = serde_json::from_str(valor) {
                        self.lastfm_key = v;
                    }
                }
                "cover_cache_max_gb" => {
                    if let Ok(v) = serde_json::from_str(valor) {
                        self.cover_cache_max_gb = v;
                    }
                }
                "cover_cache_unlimited" => {
                    if let Ok(v) = serde_json::from_str(valor) {
                        self.cover_cache_unlimited = v;
                    }
                }
                "accent_system" => {
                    if let Ok(v) = serde_json::from_str(valor) {
                        self.accent_system = v;
                    }
                }
                "fechar_para_bandeja" => {
                    if let Ok(v) = serde_json::from_str(valor) {
                        self.fechar_para_bandeja = v;
                    }
                }
                _ => {}
            }
        }
    }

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

    use super::{Locale, Settings, accent_system_supported};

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
    fn settings_kv_roundtrip_preserva_valores() {
        let origem = Settings {
            prefer_discrete_gpu: false,
            locale: Locale::Es,
            ui_scale: 1.25,
            quality: "low".into(),
            crossfade_secs: 6,
            filter_explicit: true,
            sidebar_recolhida: true,
            animated_covers: false,
            player_mode: "completa".into(),
            quality_badge: false,
            transparency: true,
            audio_device: "hw:1".into(),
            pinned_playlists: vec!["a".into(), "b".into()],
            lastfm_enabled: true,
            lastfm_key: "segredo".into(),
            cover_cache_max_gb: 0.5,
            cover_cache_unlimited: true,
            accent_system: true,
            fechar_para_bandeja: true,
            ..Settings::default()
        };
        let linhas = origem.to_kv_rows();

        // O bootstrap do aparelho nunca vira linha do banco.
        for chave in ["prefer_discrete_gpu", "locale", "ui_scale", "window_state"] {
            assert!(
                !linhas.iter().any(|(k, _)| k == chave),
                "bootstrap no banco: {chave}"
            );
        }

        let mut destino = Settings::default();
        destino.apply_kv_rows(&linhas);
        assert_eq!(destino.quality, "low");
        assert_eq!(destino.crossfade_secs, 6);
        assert!(destino.filter_explicit);
        assert!(destino.sidebar_recolhida);
        assert!(!destino.animated_covers);
        assert_eq!(destino.player_mode, "completa");
        assert!(!destino.quality_badge);
        assert!(destino.transparency);
        assert_eq!(destino.audio_device, "hw:1");
        assert_eq!(destino.pinned_playlists, ["a", "b"]);
        assert!(destino.lastfm_enabled);
        assert_eq!(destino.lastfm_key, "segredo");
        assert_eq!(destino.cover_cache_max_gb, 0.5);
        assert!(destino.cover_cache_unlimited);
        assert!(destino.accent_system);
        assert!(destino.fechar_para_bandeja);
        // O bootstrap de quem aplica fica intacto.
        assert!(destino.prefer_discrete_gpu);
        assert_eq!(destino.locale, Locale::PtBr);
        assert_eq!(destino.ui_scale, 1.0);
        assert_eq!(destino.window_state, None);

        // Chave desconhecida ou valor ilegível não derruba nem suja.
        destino.apply_kv_rows(&[
            ("campo_do_futuro".into(), "1".into()),
            ("quality".into(), "{ilegal".into()),
        ]);
        assert_eq!(destino.quality, "low");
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

    #[test]
    fn accent_system_supported_matches_platform() {
        assert_eq!(accent_system_supported(), !cfg!(target_os = "linux"));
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
