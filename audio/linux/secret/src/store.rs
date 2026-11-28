use std::collections::HashMap;
use std::fmt;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, Builder, ThreadId};

use secret_service::blocking::SecretService;
use secret_service::EncryptionType;

const APPLICATION: &str = "talune";
const SERVICE: &str = "Talune/secrets";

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
        let (sender, receiver) = mpsc::channel();
        let (ready, ready_receiver) = mpsc::channel();
        Builder::new()
            .name("talune-secret".to_string())
            .spawn(move || {
                let _ = ready.send(thread::current().id());
                serve(receiver);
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

fn serve(receiver: Receiver<Request>) {
    while let Ok(request) = receiver.recv() {
        match request {
            Request::Load { account, reply } => {
                let _ = reply.send(load(&account));
            }
            Request::Save {
                account,
                value,
                reply,
            } => {
                let _ = reply.send(save(&account, &value));
            }
            Request::Clear { account, reply } => {
                let _ = reply.send(clear(&account));
            }
        }
    }
}

fn attributes(account: &str) -> HashMap<&str, &str> {
    HashMap::from([("application", APPLICATION), ("account", account)])
}

fn service() -> SecretResult<SecretService<'static>> {
    SecretService::connect(EncryptionType::Dh).map_err(|_| SecretError)
}

fn load(account: &str) -> SecretResult<Option<Secret>> {
    let service = service()?;
    let collection = service.get_default_collection().map_err(|_| SecretError)?;
    let items = collection
        .search_items(attributes(account))
        .map_err(|_| SecretError)?;
    let Some(item) = items.first() else {
        return Ok(None);
    };
    item.unlock().map_err(|_| SecretError)?;
    let bytes = item.get_secret().map_err(|_| SecretError)?;
    match String::from_utf8(bytes) {
        Ok(text) => Ok(Some(Secret::new(text))),
        Err(error) => {
            let mut bytes = error.into_bytes();
            bytes.fill(0);
            Err(SecretError)
        }
    }
}

fn save(account: &str, value: &Secret) -> SecretResult<()> {
    let service = service()?;
    let collection = service.get_default_collection().map_err(|_| SecretError)?;
    collection
        .create_item(
            SERVICE,
            attributes(account),
            value.expose().as_bytes(),
            true,
            "text/plain",
        )
        .map_err(|_| SecretError)?;
    Ok(())
}

fn clear(account: &str) -> SecretResult<()> {
    let service = service()?;
    let collection = service.get_default_collection().map_err(|_| SecretError)?;
    for item in collection
        .search_items(attributes(account))
        .map_err(|_| SecretError)?
    {
        item.unlock().map_err(|_| SecretError)?;
        item.delete().map_err(|_| SecretError)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attributes_are_scoped_to_the_application_and_account() {
        let attrs = attributes("tokens");
        assert_eq!(attrs.get("application"), Some(&APPLICATION));
        assert_eq!(attrs.get("account"), Some(&"tokens"));
    }

    #[test]
    #[ignore = "precisa de um Secret Service em execução"]
    fn live_roundtrip() {
        let vault = SecretVault::open().expect("vault");
        let account = format!("talune-test-{}", std::process::id());
        let value = Secret::new("segredo-de-teste");
        vault.save(&account, &value).expect("save");
        assert_eq!(
            vault
                .load(&account)
                .expect("load")
                .map(|s| s.expose().to_owned()),
            Some("segredo-de-teste".to_string())
        );
        vault.clear(&account).expect("clear");
        assert!(vault.load(&account).expect("load").is_none());
    }
}
