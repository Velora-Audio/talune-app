pub mod format;

#[cfg(target_os = "macos")]
pub mod coreaudio;

#[cfg(target_os = "macos")]
pub use coreaudio::{list_devices, CoreAudioFactory, CoreAudioOutput};
pub use format::{is_bit_perfect, select_physical, PhysicalFormat, Wanted};
