#[cfg(not(windows))]
compile_error!("taluned-win runs on Windows; the macOS engine root lives in the mobile plugin");

#[cfg(windows)]
mod root;

#[cfg(windows)]
pub use root::{run, server_options, DispatchPort, EngineSnapshot};
