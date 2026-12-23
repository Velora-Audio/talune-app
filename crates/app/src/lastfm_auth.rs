//! Conta last.fm: sessão no cofre do SO, segredo no cofre e o estado
//! da UI do scrobble (armação, espera do login, backoff da descarga).
//!
//! A chave pública vai no `settings.lastfm_key`; o segredo nunca sai
//! do cofre e nunca aparece em erro, log, `Debug` ou `Display`.

use std::time::Duration;

use talune_lastfm::{LastFmClient, LastFmError, LastFmSessionData, ScrobbleArm};
use talune_platform::secrets::{KeyringStore, SecretStore};

/// Entrada da sessão (`KeyringStore("talune")`).
pub const SESSION_ENTRY: &str = "lastfm_session";
/// Entrada do segredo da API (só no cofre, nunca no settings).
const SECRET_ENTRY: &str = "lastfm_secret";

fn store() -> KeyringStore {
    KeyringStore::new("talune")
}

/// Guarda a sessão no cofre; `false` quando o cofre falhou.
pub fn save_session_in(store: &impl SecretStore, session: &LastFmSessionData) -> bool {
    let json = serde_json::to_string(session).unwrap_or_default();
    if json.is_empty() {
        return false;
    }
    if store.save(SESSION_ENTRY, &json).is_err() {
        log::warn!("last.fm: não foi possível guardar a sessão");
        return false;
    }
    true
}

/// Lê a sessão do cofre; `None` quando ausente ou ilegível.
pub fn load_session_in(store: &impl SecretStore) -> Option<LastFmSessionData> {
    let json = store.load(SESSION_ENTRY).ok()??;
    serde_json::from_str(&json).ok()
}

/// Apaga a sessão do cofre (apagar o que não existe é `Ok`).
pub fn clear_session_in(store: &impl SecretStore) {
    if store.delete(SESSION_ENTRY).is_err() {
        log::warn!("last.fm: não foi possível apagar a sessão");
    }
}

/// Guarda o segredo da API no cofre; `false` quando o cofre falhou.
pub fn save_secret_in(store: &impl SecretStore, secret: &str) -> bool {
    if secret.is_empty() {
        return false;
    }
    if store.save(SECRET_ENTRY, secret).is_err() {
        log::warn!("last.fm: não foi possível guardar o segredo");
        return false;
    }
    true
}

/// Lê o segredo da API do cofre; `None` quando ausente.
pub fn load_secret_in(store: &impl SecretStore) -> Option<String> {
    store.load(SECRET_ENTRY).ok()?
}

/// Apaga o segredo da API do cofre.
pub fn clear_secret_in(store: &impl SecretStore) {
    if store.delete(SECRET_ENTRY).is_err() {
        log::warn!("last.fm: não foi possível apagar o segredo");
    }
}

/// Guarda a sessão no cofre do aparelho.
pub fn save_session(session: &LastFmSessionData) -> bool {
    save_session_in(&store(), session)
}

/// Lê a sessão do cofre do aparelho.
pub fn load_session() -> Option<LastFmSessionData> {
    load_session_in(&store())
}

/// Apaga a sessão do cofre do aparelho.
pub fn clear_session() {
    clear_session_in(&store())
}

/// Guarda o segredo da API no cofre do aparelho.
pub fn save_secret(secret: &str) -> bool {
    save_secret_in(&store(), secret)
}

/// Lê o segredo da API do cofre do aparelho.
pub fn load_secret() -> Option<String> {
    load_secret_in(&store())
}

/// Apaga o segredo da API do cofre do aparelho.
pub fn clear_secret() {
    clear_secret_in(&store())
}

/// Monta o cliente com a chave do settings e o segredo do cofre;
/// `None` quando falta qualquer um dos dois.
pub fn client_from_parts(key: &str, store: &impl SecretStore) -> Option<LastFmClient> {
    if key.trim().is_empty() {
        return None;
    }
    let secret = load_secret_in(store)?;
    if secret.is_empty() {
        return None;
    }
    Some(LastFmClient::new(key.trim(), secret))
}

/// Monta o cliente para o login com o cofre do aparelho.
pub fn login_client(key: &str) -> Option<LastFmClient> {
    client_from_parts(key, &store())
}

/// Passo 1 do login: pede o token e devolve `(token, url)` para o
/// usuário autorizar no navegador.
pub async fn begin_login(client: &LastFmClient) -> Result<(String, String), LastFmError> {
    let token = client.get_token().await?;
    let url = client.auth_page(&token);
    Ok((token, url))
}

/// Passo 2 do login: espera o usuário autorizar o token (sonda a cada
/// 5 s; o chamador limita o total — 300 s). O erro 14 ("token ainda
/// não autorizado") não é erro: é só esperar mais.
pub async fn wait_session(
    client: &LastFmClient,
    token: &str,
) -> Result<LastFmSessionData, LastFmError> {
    loop {
        match client.get_session(token).await {
            Ok(session) => return Ok(session),
            Err(LastFmError::Api { code: 14, .. }) => {}
            Err(outro) => return Err(outro),
        }
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}

/// O estado last.fm da shell: armação do scrobble, quem está logado,
/// espera do login e backoff da descarga da fila.
#[derive(Default)]
pub struct LastFmUi {
    /// A armação da faixa atual (arma no `QueueChanged`, carimbo = início).
    pub arm: ScrobbleArm,
    /// Nome de exibição da sessão (`None` = desconectado).
    pub session_user: Option<String>,
    /// O login corre (token pedido, esperando o navegador).
    pub login_busy: bool,
    /// O detalhe legível do último login que falhou.
    pub login_error: Option<String>,
    /// Descargas da fila que falharam em sequência (backoff).
    pub fails: u32,
    /// Só tenta descarregar depois deste carimbo (ms).
    pub retry_at_ms: i64,
    /// O cofre tem o segredo (lido na abertura; colar/limpar atualiza).
    pub secret_set: bool,
    /// Um trabalho de cofre+rede corre fora da UI (o poll não empilha).
    pub io_busy: bool,
}

impl LastFmUi {
    /// Estado inicial com a sessão que já estava no cofre, se houver.
    pub fn with_session(session_user: Option<String>) -> Self {
        Self {
            session_user,
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use talune_platform::secrets::MemoryStore;

    #[test]
    fn session_roundtrip_in_memory_store() {
        let store = MemoryStore::default();
        assert!(load_session_in(&store).is_none());
        let session = LastFmSessionData::new("ouvinte", "sessao-abc");
        assert!(save_session_in(&store, &session));
        assert_eq!(load_session_in(&store), Some(session));
        clear_session_in(&store);
        assert!(load_session_in(&store).is_none());
        // Limpar de novo é Ok.
        clear_session_in(&store);
    }

    #[test]
    fn secret_roundtrip_in_memory_store() {
        let store = MemoryStore::default();
        assert!(load_secret_in(&store).is_none());
        assert!(!save_secret_in(&store, ""));
        assert!(save_secret_in(&store, "segredo-abc"));
        assert_eq!(load_secret_in(&store).as_deref(), Some("segredo-abc"));
        clear_secret_in(&store);
        assert!(load_secret_in(&store).is_none());
    }

    #[test]
    fn client_needs_key_and_secret() {
        let store = MemoryStore::default();
        assert!(client_from_parts("", &store).is_none());
        assert!(client_from_parts("chave", &store).is_none());
        assert!(save_secret_in(&store, "segredo"));
        assert!(client_from_parts("", &store).is_none());
        assert!(client_from_parts("chave", &store).is_some());
    }

    #[test]
    fn corrupt_session_json_yields_none() {
        let store = MemoryStore::default();
        store.save(SESSION_ENTRY, "{isto nao e json}").unwrap();
        assert!(load_session_in(&store).is_none());
    }
}
