use std::ffi::OsString;
use std::path::PathBuf;

use talune_engine_dispatch::Dispatcher;

const APP_DIR: &str = "Talune";
const SETTINGS_FILE: &str = "settings.sqlite";
const LIBRARY_FILE: &str = "library.sqlite";

fn rooted(base: Option<OsString>) -> Option<PathBuf> {
    let base = PathBuf::from(base.filter(|value| !value.is_empty())?);
    base.is_absolute().then_some(base)
}

pub fn windows_cover_cache(local_app_data: Option<OsString>) -> Option<PathBuf> {
    Some(
        rooted(local_app_data)?
            .join(APP_DIR)
            .join("cache")
            .join("covers"),
    )
}

pub fn windows_settings(local_app_data: Option<OsString>) -> Option<PathBuf> {
    Some(rooted(local_app_data)?.join(APP_DIR).join(SETTINGS_FILE))
}

pub fn windows_library(local_app_data: Option<OsString>) -> Option<PathBuf> {
    Some(rooted(local_app_data)?.join(APP_DIR).join(LIBRARY_FILE))
}

pub fn macos_cover_cache(home: Option<OsString>) -> Option<PathBuf> {
    Some(
        rooted(home)?
            .join("Library")
            .join("Caches")
            .join(APP_DIR)
            .join("covers"),
    )
}

pub fn macos_settings(home: Option<OsString>) -> Option<PathBuf> {
    Some(
        rooted(home)?
            .join("Library")
            .join("Application Support")
            .join(APP_DIR)
            .join(SETTINGS_FILE),
    )
}

pub fn macos_library(home: Option<OsString>) -> Option<PathBuf> {
    Some(
        rooted(home)?
            .join("Library")
            .join("Application Support")
            .join(APP_DIR)
            .join(LIBRARY_FILE),
    )
}

#[cfg(windows)]
pub fn cover_cache_dir() -> Option<PathBuf> {
    windows_cover_cache(std::env::var_os("LOCALAPPDATA"))
}

#[cfg(windows)]
pub fn settings_path() -> Option<PathBuf> {
    windows_settings(std::env::var_os("LOCALAPPDATA"))
}

#[cfg(windows)]
pub fn library_path() -> Option<PathBuf> {
    windows_library(std::env::var_os("LOCALAPPDATA"))
}

#[cfg(target_os = "macos")]
pub fn cover_cache_dir() -> Option<PathBuf> {
    macos_cover_cache(std::env::var_os("HOME"))
}

#[cfg(target_os = "macos")]
pub fn settings_path() -> Option<PathBuf> {
    macos_settings(std::env::var_os("HOME"))
}

#[cfg(target_os = "macos")]
pub fn library_path() -> Option<PathBuf> {
    macos_library(std::env::var_os("HOME"))
}

#[cfg(target_os = "linux")]
fn linux_cache_base() -> Option<PathBuf> {
    std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .map(|home| home.join(".cache"))
        })
}

#[cfg(target_os = "linux")]
fn linux_config_base() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .map(|home| home.join(".config"))
        })
}

#[cfg(target_os = "linux")]
pub fn cover_cache_dir() -> Option<PathBuf> {
    Some(linux_cache_base()?.join(APP_DIR).join("covers"))
}

#[cfg(target_os = "linux")]
pub fn settings_path() -> Option<PathBuf> {
    Some(linux_config_base()?.join(APP_DIR).join(SETTINGS_FILE))
}

#[cfg(target_os = "linux")]
pub fn library_path() -> Option<PathBuf> {
    Some(linux_config_base()?.join(APP_DIR).join(LIBRARY_FILE))
}

pub fn equip(dispatcher: Dispatcher) -> Dispatcher {
    let dispatcher = match cover_cache_dir() {
        Some(dir) => dispatcher.with_images(dir),
        None => {
            eprintln!("talune-engine: sem diretório de cache; capas desligadas");
            dispatcher
        }
    };
    let dispatcher = match settings_path() {
        Some(path) => dispatcher.with_settings(path),
        None => {
            eprintln!("talune-engine: sem diretório de dados; preferências desligadas");
            dispatcher
        }
    };
    match library_path() {
        Some(path) => dispatcher.with_library(path),
        None => dispatcher,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    const WINDOWS_BASE: &str = r"C:\Users\fulano\AppData\Local";
    #[cfg(not(windows))]
    const WINDOWS_BASE: &str = "/local/fulano";

    #[cfg(windows)]
    const MAC_BASE: &str = r"C:\Users\fulano";
    #[cfg(not(windows))]
    const MAC_BASE: &str = "/Users/fulano";

    #[test]
    fn windows_paths_live_under_talune_in_local_app_data() {
        let base = PathBuf::from(WINDOWS_BASE);
        assert_eq!(
            windows_cover_cache(Some(WINDOWS_BASE.into())),
            Some(base.join("Talune").join("cache").join("covers"))
        );
        assert_eq!(
            windows_settings(Some(WINDOWS_BASE.into())),
            Some(base.join("Talune").join("settings.sqlite"))
        );
        assert_eq!(
            windows_library(Some(WINDOWS_BASE.into())),
            Some(base.join("Talune").join("library.sqlite"))
        );
    }

    #[test]
    fn macos_paths_use_caches_for_covers_and_application_support_for_settings() {
        let base = PathBuf::from(MAC_BASE);
        assert_eq!(
            macos_cover_cache(Some(MAC_BASE.into())),
            Some(
                base.join("Library")
                    .join("Caches")
                    .join("Talune")
                    .join("covers")
            )
        );
        assert_eq!(
            macos_settings(Some(MAC_BASE.into())),
            Some(
                base.join("Library")
                    .join("Application Support")
                    .join("Talune")
                    .join("settings.sqlite")
            )
        );
        assert_eq!(
            macos_library(Some(MAC_BASE.into())),
            Some(
                base.join("Library")
                    .join("Application Support")
                    .join("Talune")
                    .join("library.sqlite")
            )
        );
    }

    #[test]
    fn missing_empty_or_relative_base_turns_the_service_off() {
        for base in [
            None,
            Some(OsString::new()),
            Some(OsString::from("relativo")),
        ] {
            assert_eq!(windows_cover_cache(base.clone()), None);
            assert_eq!(windows_settings(base.clone()), None);
            assert_eq!(macos_cover_cache(base.clone()), None);
            assert_eq!(macos_settings(base), None);
        }
    }

    #[test]
    fn cover_cache_and_settings_never_share_a_path() {
        assert_ne!(
            windows_cover_cache(Some(WINDOWS_BASE.into())),
            windows_settings(Some(WINDOWS_BASE.into()))
        );
    }
}
