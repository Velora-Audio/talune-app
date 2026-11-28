#[cfg(target_os = "linux")]
mod store;

#[cfg(target_os = "linux")]
pub use store::{Secret, SecretError, SecretResult, SecretStore, SecretVault};
