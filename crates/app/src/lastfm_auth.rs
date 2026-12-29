//! Conta last.fm: sessão no cofre do SO, credenciais embutidas no
//! binário e o estado da UI do scrobble (armação, espera do login,
//! backoff da descarga).
//!
//! A chave e o segredo vêm do build (`TALUNE_LASTFM_API_KEY` e
//! `TALUNE_LASTFM_API_SECRET`); o usuário nunca cola nada. O segredo
//! nunca aparece em erro, log, `Debug` ou `Display`. Sem chave
//! embutida, a seção some da tela. A entrada antiga do cofre
//! (`lastfm_secret`) e o `lastfm_key` do settings são ignorados, mas
//! o arquivo de settings continua lendo sem erro.

use std::time::Duration;

use talune_lastfm::{LastFmClient, LastFmError, LastFmSessionData, ScrobbleArm};
use talune_platform::secrets::{KeyringStore, SecretStore};

/// Entrada da sessão (`KeyringStore("talune")`).
pub const SESSION_ENTRY: &str = "lastfm_session";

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

/// Junta chave e segredo vindos do build; `None` quando qualquer um
/// falta ou vem vazio (pura, para teste).
pub fn credentials_from(
    key: Option<&'static str>,
    secret: Option<&'static str>,
) -> Option<(&'static str, &'static str)> {
    let chave = key.filter(|k| !k.trim().is_empty())?;
    let segredo = secret.filter(|s| !s.trim().is_empty())?;
    Some((chave, segredo))
}

/// Lê a chave e o segredo embutidos no build; `None` quando o build
/// não trouxe algum dos dois (a seção some da tela nesse caso).
pub fn embedded_credentials() -> Option<(&'static str, &'static str)> {
    credentials_from(
        option_env!("TALUNE_LASTFM_API_KEY"),
        option_env!("TALUNE_LASTFM_API_SECRET"),
    )
}

/// Monta o cliente com as credenciais embutidas; `None` sem elas.
pub fn embedded_client() -> Option<LastFmClient> {
    let (chave, segredo) = embedded_credentials()?;
    Some(LastFmClient::new(chave, segredo))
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
    fn credentials_from_none_se_faltar_ou_vazio() {
        assert!(credentials_from(None, None).is_none());
        assert!(credentials_from(None, Some("s")).is_none());
        assert!(credentials_from(Some("k"), None).is_none());
        assert!(credentials_from(Some(""), Some("s")).is_none());
        assert!(credentials_from(Some("k"), Some("")).is_none());
        assert_eq!(credentials_from(Some("k"), Some("s")), Some(("k", "s")));
    }

    #[test]
    fn corrupt_session_json_yields_none() {
        let store = MemoryStore::default();
        store.save(SESSION_ENTRY, "{isto nao e json}").unwrap();
        assert!(load_session_in(&store).is_none());
    }
}
