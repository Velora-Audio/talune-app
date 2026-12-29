//! Diretórios de aplicação independentes de plataforma.

use std::path::{Path, PathBuf};

/// O dir dos mp4 das capas animadas dentro do cache do app.
pub const VIDEO_COVER_CACHE_DIR: &str = "video-covers";

/// O dir dos jpg das capas fixas dentro do cache do app (URL canônica
/// 1280 única por capa, ver `url_canonica_1280` no app).
pub const STILL_COVER_CACHE_DIR: &str = "still-covers";

/// O dir dos jpegs desfocados do fundo giratório (128 px, um por capa).
pub const NP_BACKDROP_CACHE_DIR: &str = "np-backdrop";

/// Diretórios de dados do aplicativo: configuração, estado e cache.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDirs {
    /// Configurações do usuário (podem ser sincronizadas pelo SO).
    pub config: PathBuf,
    /// Estado que persiste entre execuções, mas não é configuração.
    pub state: PathBuf,
    /// Dados descartáveis (cache).
    pub cache: PathBuf,
}

impl AppDirs {
    /// Diretórios padrão do SO para um aplicativo identificado por
    /// `qualifier`/`organization`/`application`; `None` se o SO não os define.
    ///
    /// No Linux (XDG): `config_dir`, `cache_dir` e `state_dir`; sem `state_dir`
    /// (ou em outros sistemas), usa `data_local_dir` como estado.
    pub fn for_app(qualifier: &str, organization: &str, application: &str) -> Option<AppDirs> {
        let dirs = directories::ProjectDirs::from(qualifier, organization, application)?;
        Some(AppDirs {
            config: dirs.config_dir().to_path_buf(),
            state: dirs
                .state_dir()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| dirs.data_local_dir().to_path_buf()),
            cache: dirs.cache_dir().to_path_buf(),
        })
    }

    /// O cache das letras: `tidal-{id}.json` do TIDAL e `{sha1}.json`
    /// do LRCLIB (o "não achei" incluso, 30 dias).
    pub fn lyrics_cache_dir(&self) -> PathBuf {
        self.cache.join("lyrics")
    }

    /// O cache dos mp4 das capas animadas (`uuid+tamanho` por arquivo).
    pub fn video_cover_cache_dir(&self) -> PathBuf {
        self.cache.join(VIDEO_COVER_CACHE_DIR)
    }

    /// O cache dos jpg das capas fixas (URL canônica 1280, um arquivo
    /// por capa qualquer que seja o tamanho pintado).
    pub fn still_cover_cache_dir(&self) -> PathBuf {
        self.cache.join(STILL_COVER_CACHE_DIR)
    }

    /// O cache das desfocadas do fundo giratório (128 px, uma por capa).
    pub fn np_backdrop_cache_dir(&self) -> PathBuf {
        self.cache.join(NP_BACKDROP_CACHE_DIR)
    }

    /// Diretórios enraizados em `root` (`root/config`, `root/state`, `root/cache`).
    ///
    /// Para testes e perfis alternativos.
    pub fn under(root: &Path) -> AppDirs {
        AppDirs {
            config: root.join("config"),
            state: root.join("state"),
            cache: root.join("cache"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn under_builds_three_dirs() {
        let dirs = AppDirs::under(Path::new("/r"));
        assert_eq!(dirs.config, PathBuf::from("/r/config"));
        assert_eq!(dirs.state, PathBuf::from("/r/state"));
        assert_eq!(dirs.cache, PathBuf::from("/r/cache"));
    }

    #[test]
    fn lyrics_cache_dir_nests_under_cache() {
        let dirs = AppDirs::under(Path::new("/r"));
        assert_eq!(dirs.lyrics_cache_dir(), PathBuf::from("/r/cache/lyrics"));
    }

    #[test]
    fn video_cover_cache_dir_nests_under_cache() {
        let dirs = AppDirs::under(Path::new("/r"));
        assert_eq!(
            dirs.video_cover_cache_dir(),
            PathBuf::from("/r/cache/video-covers")
        );
    }

    #[test]
    fn still_cover_cache_dir_nests_under_cache() {
        let dirs = AppDirs::under(Path::new("/r"));
        assert_eq!(
            dirs.still_cover_cache_dir(),
            PathBuf::from("/r/cache/still-covers")
        );
    }
}
