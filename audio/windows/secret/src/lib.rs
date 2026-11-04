#[cfg(windows)]
mod store;

#[cfg(windows)]
pub use store::{Secret, SecretError, SecretResult, SecretStore, SecretVault};
