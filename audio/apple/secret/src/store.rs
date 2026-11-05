use security_framework::passwords::{
    delete_generic_password, get_generic_password, set_generic_password,
};
use std::fmt;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, Builder, ThreadId};

const SERVICE: &str = "Talune/secrets";
const ITEM_NOT_FOUND: i32 = -25300;

pub type SecretResult<T> = std::result::Result<T, SecretError>;

pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        unsafe {
            self.0.as_bytes_mut().fill(0);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecretError;

impl fmt::Display for SecretError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("secret store unavailable")
    }
}

impl std::error::Error for SecretError {}

pub trait SecretStore: Send + Sync {
    fn load(&self, account: &str) -> SecretResult<Option<Secret>>;
    fn save(&self, account: &str, value: &Secret) -> SecretResult<()>;
    fn clear(&self, account: &str) -> SecretResult<()>;
}

pub struct SecretVault {
    sender: Sender<Request>,
    worker: ThreadId,
}

impl SecretVault {
    pub fn open() -> SecretResult<Self> {
        Self::with_service(SERVICE)
    }

    pub fn with_service(service: impl Into<String>) -> SecretResult<Self> {
        let service = service.into();
        let (sender, receiver) = mpsc::channel();
        let (ready, ready_receiver) = mpsc::channel();
        Builder::new()
            .name("talune-secret".to_string())
            .spawn(move || {
                let _ = ready.send(thread::current().id());
                serve(KeychainSecretStore::new(service), receiver);
            })
            .map_err(|_| SecretError)?;
        let worker = ready_receiver.recv().map_err(|_| SecretError)?;
        Ok(Self { sender, worker })
    }

    pub fn worker_thread_id(&self) -> ThreadId {
        self.worker
    }
}

impl SecretStore for SecretVault {
    fn load(&self, account: &str) -> SecretResult<Option<Secret>> {
        let (reply, response) = mpsc::channel();
        self.sender
            .send(Request::Load {
                account: account.to_string(),
                reply,
            })
            .map_err(|_| SecretError)?;
        response.recv().map_err(|_| SecretError)?
    }

    fn save(&self, account: &str, value: &Secret) -> SecretResult<()> {
        let (reply, response) = mpsc::channel();
        self.sender
            .send(Request::Save {
                account: account.to_string(),
                value: Secret::new(value.expose().to_owned()),
                reply,
            })
            .map_err(|_| SecretError)?;
        response.recv().map_err(|_| SecretError)?
    }

    fn clear(&self, account: &str) -> SecretResult<()> {
        let (reply, response) = mpsc::channel();
        self.sender
            .send(Request::Clear {
                account: account.to_string(),
                reply,
            })
            .map_err(|_| SecretError)?;
        response.recv().map_err(|_| SecretError)?
    }
}

type Reply<T> = Sender<SecretResult<T>>;

enum Request {
    Load {
        account: String,
        reply: Reply<Option<Secret>>,
    },
    Save {
        account: String,
        value: Secret,
        reply: Reply<()>,
    },
    Clear {
        account: String,
        reply: Reply<()>,
    },
}

fn serve(store: KeychainSecretStore, receiver: Receiver<Request>) {
    while let Ok(request) = receiver.recv() {
        match request {
            Request::Load { account, reply } => {
                let _ = reply.send(store.load(&account));
            }
            Request::Save {
                account,
                value,
                reply,
            } => {
                let _ = reply.send(store.save(&account, &value));
            }
            Request::Clear { account, reply } => {
                let _ = reply.send(store.clear(&account));
            }
        }
    }
}

struct KeychainSecretStore {
    service: String,
}

impl KeychainSecretStore {
    fn new(service: String) -> Self {
        Self { service }
    }

    fn load(&self, account: &str) -> SecretResult<Option<Secret>> {
        let account = safe_account(account);
        match get_generic_password(&self.service, &account) {
            Ok(bytes) => match String::from_utf8(bytes) {
                Ok(text) => Ok(Some(Secret::new(text))),
                Err(error) => {
                    let mut bytes = error.into_bytes();
                    bytes.fill(0);
                    Err(SecretError)
                }
            },
            Err(error) if error.code() == ITEM_NOT_FOUND => Ok(None),
            Err(_) => Err(SecretError),
        }
    }

    fn save(&self, account: &str, value: &Secret) -> SecretResult<()> {
        let account = safe_account(account);
        set_generic_password(&self.service, &account, value.expose().as_bytes())
            .map_err(|_| SecretError)
    }

    fn clear(&self, account: &str) -> SecretResult<()> {
        let account = safe_account(account);
        match delete_generic_password(&self.service, &account) {
            Ok(()) => Ok(()),
            Err(error) if error.code() == ITEM_NOT_FOUND => Ok(()),
            Err(_) => Err(SecretError),
        }
    }
}

fn safe_account(account: &str) -> String {
    let mapped: String = account
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') {
                character
            } else {
                '_'
            }
        })
        .collect();
    if mapped.is_empty() {
        "default".to_string()
    } else {
        mapped
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_service() -> String {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default();
        format!("talune-test-{}-{stamp}", std::process::id())
    }

    #[test]
    fn keychain_round_trip_returns_stored_secret() {
        let vault = SecretVault::with_service(temporary_service()).expect("abrir cofre");
        let secret = Secret::new("segredo-de-teste");
        vault.save("tokens", &secret).expect("gravar");
        let loaded = vault.load("tokens").expect("ler").expect("presente");
        assert_eq!(loaded.expose(), "segredo-de-teste");
        vault.clear("tokens").expect("limpar");
        assert!(vault.load("tokens").expect("ler vazio").is_none());
    }

    #[test]
    fn account_names_are_sanitized() {
        assert_eq!(safe_account("../tokens"), "___tokens");
        assert_eq!(safe_account(""), "default");
        assert_eq!(safe_account("tokens"), "tokens");
    }

    #[test]
    fn storing_runs_on_a_dedicated_thread() {
        let vault = SecretVault::with_service(temporary_service()).expect("abrir cofre");
        assert_ne!(vault.worker_thread_id(), thread::current().id());
    }

    #[test]
    fn storage_errors_are_opaque() {
        let error = SecretError;
        assert_eq!(error.to_string(), "secret store unavailable");
        assert!(!format!("{error:?}").contains("Keychain"));
    }

    #[test]
    fn missing_account_loads_none_and_clear_is_idempotent() {
        let vault = SecretVault::with_service(temporary_service()).expect("abrir cofre");
        assert!(vault.load("ausente").expect("ler vazio").is_none());
        vault.clear("ausente").expect("limpar vazio");
    }
}
