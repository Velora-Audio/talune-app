use anyhow::{Context, Result};
use std::fmt;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, Builder, ThreadId};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
};

const ENTROPY: &[u8] = b"talune-tokens-v1";
const STORE_DIR: &str = "Talune/secrets";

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
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .ok_or(SecretError)?;
        Self::with_base(base.join(STORE_DIR))
    }

    pub fn with_base(base: impl Into<PathBuf>) -> SecretResult<Self> {
        let base = base.into();
        let (sender, receiver) = mpsc::channel();
        let (ready, ready_receiver) = mpsc::channel();
        Builder::new()
            .name("talune-secret".to_string())
            .spawn(move || {
                let _ = ready.send(thread::current().id());
                serve(DpapiSecretStore::new(base), receiver);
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

fn serve(store: DpapiSecretStore, receiver: Receiver<Request>) {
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

struct DpapiSecretStore {
    base: PathBuf,
}

impl DpapiSecretStore {
    fn new(base: PathBuf) -> Self {
        Self { base }
    }

    fn path(&self, account: &str) -> PathBuf {
        self.base.join(format!("{}.bin", safe_account(account)))
    }

    fn load(&self, account: &str) -> SecretResult<Option<Secret>> {
        let path = self.path(account);
        let protected = match fs::read(&path) {
            Ok(value) => value,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(SecretError),
        };
        let plain = unprotect(&protected).map_err(|_| SecretError)?;
        match String::from_utf8(plain) {
            Ok(text) => Ok(Some(Secret::new(text))),
            Err(error) => {
                let mut bytes = error.into_bytes();
                bytes.fill(0);
                Err(SecretError)
            }
        }
    }

    fn save(&self, account: &str, value: &Secret) -> SecretResult<()> {
        let path = self.path(account);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|_| SecretError)?;
        }
        let protected = protect(value.expose().as_bytes()).map_err(|_| SecretError)?;
        let temporary = path.with_extension("bin.tmp");
        fs::write(&temporary, protected).map_err(|_| SecretError)?;
        if fs::rename(&temporary, &path).is_err() {
            let _ = fs::remove_file(&path);
            fs::rename(&temporary, &path).map_err(|_| SecretError)?;
        }
        Ok(())
    }

    fn clear(&self, account: &str) -> SecretResult<()> {
        let path = self.path(account);
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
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

fn protect(data: &[u8]) -> Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(data.len()).context("segredo grande demais")?,
        pbData: data.as_ptr() as *mut u8,
    };
    let entropy = CRYPT_INTEGER_BLOB {
        cbData: ENTROPY.len() as u32,
        pbData: ENTROPY.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(
            &input,
            PCWSTR::null(),
            Some(&entropy),
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
        .context("DPAPI recusou proteger")?;
        Ok(take_blob(output))
    }
}

fn unprotect(data: &[u8]) -> Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(data.len()).context("cofre grande demais")?,
        pbData: data.as_ptr() as *mut u8,
    };
    let entropy = CRYPT_INTEGER_BLOB {
        cbData: ENTROPY.len() as u32,
        pbData: ENTROPY.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(
            &input,
            None,
            Some(&entropy),
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
        .context("DPAPI recusou abrir")?;
        Ok(take_blob(output))
    }
}

fn take_blob(blob: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    if blob.pbData.is_null() || blob.cbData == 0 {
        return Vec::new();
    }
    let bytes = unsafe { std::slice::from_raw_parts(blob.pbData, blob.cbData as usize) }.to_vec();
    unsafe {
        let _ = LocalFree(Some(HLOCAL(blob.pbData as _)));
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_base() -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default();
        std::env::temp_dir().join(format!("talune-store-{}-{stamp}", std::process::id()))
    }

    #[test]
    fn dpapi_round_trip_does_not_write_plaintext() {
        let base = temporary_base();
        let store = SecretVault::with_base(&base).expect("abrir cofre");
        let secret = Secret::new("segredo-de-teste");
        store.save("tokens", &secret).expect("gravar");
        let loaded = store.load("tokens").expect("ler").expect("presente");
        assert_eq!(loaded.expose(), "segredo-de-teste");
        let raw = fs::read(base.join("tokens.bin")).expect("arquivo");
        assert_ne!(raw, b"segredo-de-teste");
        assert!(!raw
            .windows(b"segredo-de-teste".len())
            .any(|window| window == b"segredo-de-teste"));
        store.clear("tokens").expect("limpar");
        assert!(store.load("tokens").expect("ler vazio").is_none());
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn account_names_cannot_escape_the_store_directory() {
        assert_eq!(safe_account("../tokens"), "___tokens");
        assert_eq!(safe_account(""), "default");
        assert_eq!(safe_account("tokens"), "tokens");
    }

    #[test]
    fn storing_runs_on_a_dedicated_thread() {
        let base = temporary_base();
        let store = SecretVault::with_base(&base).expect("abrir cofre");
        assert_ne!(store.worker_thread_id(), thread::current().id());
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn storage_errors_are_opaque() {
        let error = SecretError;
        assert_eq!(error.to_string(), "secret store unavailable");
        assert!(!format!("{error:?}").contains("DPAPI"));
    }

    #[test]
    fn corrupted_store_is_rejected_without_detail() {
        let base = temporary_base();
        fs::create_dir_all(&base).expect("diretório");
        fs::write(base.join("tokens.bin"), b"not-dpapi").expect("arquivo");
        let store = SecretVault::with_base(&base).expect("abrir cofre");
        let error = store.load("tokens").err().expect("erro");
        assert_eq!(error.to_string(), "secret store unavailable");
        let _ = fs::remove_dir_all(base);
    }
}
