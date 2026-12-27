//! Integração com o sistema operacional (reutilizável, sem TIDAL).

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub mod autostart;
pub mod diskspace;
pub mod fs;
pub mod instance;
pub mod opener;
pub mod paths;
pub mod power;
#[cfg(target_os = "linux")]
pub mod scheme;
pub mod secrets;
