#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
compile_error!("talune engine root runs on Windows, Linux or macOS (MacEngine in-process)");

pub mod media;

#[cfg(windows)]
mod root;

#[cfg(windows)]
pub use root::{run, server_options, DispatchPort, EngineSnapshot};

#[cfg(target_os = "macos")]
mod mac;

#[cfg(target_os = "macos")]
pub use mac::MacEngine;

#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "linux")]
pub use linux::run;
