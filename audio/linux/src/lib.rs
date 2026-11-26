#[cfg(target_os = "linux")]
mod output;

#[cfg(target_os = "linux")]
pub use output::{LinuxFactory, LinuxOutput, DEFAULT_DEVICE, DEFAULT_DEVICE_NAME};
