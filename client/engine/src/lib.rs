#[cfg(not(any(windows, target_os = "macos")))]
compile_error!("talune engine root runs on Windows (taluned-win) or macOS (MacEngine in-process)");

pub mod media;

#[cfg(windows)]
mod root;

#[cfg(windows)]
pub use root::{run, server_options, DispatchPort, EngineSnapshot};

#[cfg(target_os = "macos")]
mod mac;

#[cfg(target_os = "macos")]
pub use mac::MacEngine;
