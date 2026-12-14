//! Sessão TIDAL do app: grant no cofre do SO, refresh via `Tokens`,
//! login por código de dispositivo (`--login`).

use std::sync::Arc;

use talune_platform::secrets::{KeyringStore, SecretStore};
use talune_tidal::api::TidalApi;
use talune_tidal::auth::{TidalGrant, device_poll, device_start};
use talune_tidal::config::{ClientConfig, ClientIds, Endpoints};
use talune_tidal::http::{HttpConfig, ProxyConfig, build_client};
use talune_tidal::tokens::Tokens;

pub const USER_AGENT: &str = "Talune-GPUI/0.1";
const GRANT_KEY: &str = "grant";

pub fn http_client() -> reqwest::Client {
    build_client(&HttpConfig {
        proxy: ProxyConfig::System,
        user_agent: USER_AGENT.to_string(),
    })
    .expect("cliente HTTP do app")
}

fn store() -> KeyringStore {
    KeyringStore::new("talune")
}

pub fn save_grant(grant: &TidalGrant) {
    let json = serde_json::to_string(grant).expect("grant serializável");
    if let Err(error) = store().save(GRANT_KEY, &json) {
        log::warn!("não foi possível guardar a sessão: {error}");
    }
}

pub fn load_grant() -> Option<TidalGrant> {
    let json = store().load(GRANT_KEY).ok()??;
    let grant: TidalGrant = serde_json::from_str(&json).ok()?;
    grant.valid().then_some(grant)
}

pub fn api_from_grant(grant: TidalGrant) -> Arc<TidalApi> {
    let http = http_client();
    let tokens = Tokens::new(
        grant,
        http.clone(),
        Endpoints::default(),
        Arc::new(save_grant),
    );
    Arc::new(TidalApi::new(http, Endpoints::default(), tokens))
}

pub fn clear_grant() {
    if let Err(error) = store().delete(GRANT_KEY) {
        log::warn!("não foi possível apagar a sessão: {error}");
    }
}

pub fn restore_api() -> Option<Arc<TidalApi>> {
    load_grant().map(api_from_grant)
}

/// Começa um login por código de dispositivo: devolve o código para a UI
/// mostrar e o canal de cancelamento (`send_replace(true)` cancela).
pub async fn device_begin() -> Result<
    (
        talune_tidal::auth::DeviceCode,
        tokio::sync::watch::Sender<bool>,
    ),
    Box<dyn std::error::Error + Send + Sync>,
> {
    let http = http_client();
    let ep = Endpoints::default();
    let cfg = ClientConfig::device(&ClientIds::default());
    let code = device_start(&http, &ep, &cfg).await?;
    let (tx, _rx) = tokio::sync::watch::channel(false);
    Ok((code, tx))
}

/// Espera a autorização de um `device_begin`, guarda a sessão e devolve
/// a API pronta. Cancelar pelo `Sender` encerra com erro.
pub async fn device_finish(
    code: talune_tidal::auth::DeviceCode,
    cancel: tokio::sync::watch::Receiver<bool>,
) -> Result<Arc<TidalApi>, Box<dyn std::error::Error + Send + Sync>> {
    let http = http_client();
    let ep = Endpoints::default();
    let cfg = ClientConfig::device(&ClientIds::default());
    let grant = device_poll(&http, &ep, &cfg, &code, cancel).await?;
    save_grant(&grant);
    Ok(api_from_grant(grant))
}

/// Login por código de dispositivo: imprime a URL, abre no navegador e
/// espera a autorização. Devolve a API pronta.
pub async fn login_device() -> Result<Arc<TidalApi>, Box<dyn std::error::Error + Send + Sync>> {
    let (code, tx) = device_begin().await?;
    println!(
        "Abra {} e confirme o código {}",
        code.verification_uri_complete, code.user_code
    );
    let _ = open::that(&code.verification_uri_complete);
    device_finish(code, tx.subscribe()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grant_roundtrip_json() {
        let grant = TidalGrant {
            client_id: "client".into(),
            refresh_token: "refresh".into(),
            user_id: 42,
            ..Default::default()
        };
        let json = serde_json::to_string(&grant).expect("serializa");
        let back: TidalGrant = serde_json::from_str(&json).expect("desserializa");
        assert!(back.valid());
        assert!(!json.contains("access_token\":\"refresh"));
    }
}
