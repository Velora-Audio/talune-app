#[cfg(target_os = "macos")]
mod store;

#[cfg(target_os = "macos")]
pub use store::{Secret, SecretError, SecretResult, SecretStore, SecretVault};
