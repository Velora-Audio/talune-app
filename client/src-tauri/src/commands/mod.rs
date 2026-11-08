use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::json;
use tauri::{
    AppHandle, Emitter, Manager, Runtime, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};
use tauri_plugin_clipboard_manager::ClipboardExt;
use url::Url;

use super::engine::{self, EngineError};

const JANELA_AUTH: &str = "talune-auth";
const JANELA_AUTH_TITULO: &str = "Entrar com TIDAL";
const JANELA_AUTH_LARGURA: f64 = 480.0;
const JANELA_AUTH_ALTURA: f64 = 640.0;
const POLL_AUTH: Duration = Duration::from_millis(900);
const PRAZO_AUTORIZACAO_MIN: u64 = 60;
const PRAZO_AUTORIZACAO_MAX: u64 = 3600;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ClientInfo {
    pub version: &'static str,
    pub plataforma: &'static str,
    pub material: Option<&'static str>,
}

pub struct MaterialAplicado(pub Mutex<Option<&'static str>>);

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AuthStatus {
    pub signed_in: bool,
    pub display_name: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AuthChallenge {
    pub login_id: String,
    pub flow: String,
    pub user_code: String,
    pub verification_uri: String,
    pub verification_uri_complete: Option<String>,
    pub expires_in: u64,
    pub interval: u64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TrackSummary {
    pub track_id: String,
    pub title: String,
    pub artist_name: String,
    pub duration_ms: u64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CatalogResults {
    pub tracks: Vec<TrackSummary>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LibraryResults {
    pub tracks: Vec<TrackSummary>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CatalogHomeItem {
    #[serde(rename = "type")]
    pub item_type: String,
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub image_id: Option<String>,
    pub quality: Option<String>,
    pub artist_id: Option<String>,
    pub explicit: Option<bool>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CatalogHomeSection {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub layout: Option<String>,
    pub items: Vec<CatalogHomeItem>,
    pub next_cursor: Option<String>,
    pub requires_session: bool,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CatalogImageTemplate {
    pub url: String,
    pub sizes: Vec<u32>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CatalogHomePage {
    pub sections: Vec<CatalogHomeSection>,
    pub audience: Option<String>,
    pub country: Option<String>,
    pub locale: Option<String>,
    pub images: Option<CatalogImageTemplate>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CatalogDetailItem {
    #[serde(rename = "type")]
    pub item_type: String,
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub image_id: Option<String>,
    pub quality: Option<String>,
    pub duration_ms: Option<u64>,
    pub track_number: Option<u32>,
    pub volume_number: Option<u32>,
    pub release_date: Option<String>,
    pub item_count: Option<u32>,
    pub explicit: Option<bool>,
    pub available: Option<bool>,
    pub artist_id: Option<String>,
    pub album_id: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CatalogDetailSection {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub layout: Option<String>,
    pub items: Vec<CatalogDetailItem>,
    pub next_cursor: Option<String>,
    pub requires_session: bool,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CatalogDetailPage {
    pub item: Option<CatalogDetailItem>,
    pub sections: Vec<CatalogDetailSection>,
    pub audience: Option<String>,
    pub country: Option<String>,
    pub locale: Option<String>,
    pub images: Option<CatalogImageTemplate>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct QueueStatus {
    pub track_id: String,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub is_playing: bool,
    pub volume: Option<f64>,
    pub volume_forced: Option<bool>,
    pub repeat: Option<String>,
    pub quality_label: Option<String>,
    pub quality_tier: Option<String>,
    pub source_title: Option<String>,
    pub error: Option<String>,
    pub buffering: Option<bool>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TrackRef {
    pub track_id: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct QueueView {
    pub track_ids: Vec<String>,
    pub index: usize,
    pub shuffled: Option<bool>,
    pub source_title: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSummary {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

pub struct FakePlayer {
    index: usize,
    is_playing: bool,
    position_ms: u64,
    volume: f64,
    volume_forced: bool,
    sem_faixa: bool,
    shuffled: bool,
    quality_label: Option<String>,
    repeat: Option<String>,
}

impl Default for FakePlayer {
    fn default() -> Self {
        Self {
            index: 0,
            is_playing: false,
            position_ms: 0,
            volume: 1.0,
            volume_forced: false,
            sem_faixa: false,
            shuffled: false,
            quality_label: None,
            repeat: None,
        }
    }
}

fn fake_catalog() -> Vec<TrackSummary> {
    vec![
        TrackSummary {
            track_id: String::from("fake-track-01"),
            title: String::from("Fake Primeira Faixa"),
            artist_name: String::from("Talune Fake"),
            duration_ms: 183_000,
        },
        TrackSummary {
            track_id: String::from("fake-track-02"),
            title: String::from("Fake Segunda Faixa"),
            artist_name: String::from("Talune Fake"),
            duration_ms: 214_000,
        },
        TrackSummary {
            track_id: String::from("fake-track-03"),
            title: String::from("Fake Terceira Faixa"),
            artist_name: String::from("Talune Fake"),
            duration_ms: 197_000,
        },
    ]
}

fn lock_player<'a>(
    state: &'a State<'_, Mutex<FakePlayer>>,
) -> Result<MutexGuard<'a, FakePlayer>, EngineError> {
    state
        .lock()
        .map_err(|_| EngineError::new("player_locked", "player indisponivel", false))
}

fn status_for(player: &FakePlayer) -> Result<QueueStatus, EngineError> {
    if player.sem_faixa {
        return Ok(fake_status("", 0, 0, false, player));
    }
    fake_catalog()
        .get(player.index)
        .map(|track| {
            fake_status(
                &track.track_id,
                player.position_ms,
                track.duration_ms,
                player.is_playing,
                player,
            )
        })
        .ok_or_else(|| EngineError::new("player_empty", "faixa fake fora de alcance", false))
}

fn fake_status(
    track_id: &str,
    position_ms: u64,
    duration_ms: u64,
    is_playing: bool,
    player: &FakePlayer,
) -> QueueStatus {
    QueueStatus {
        track_id: track_id.to_owned(),
        position_ms,
        duration_ms,
        is_playing,
        volume: Some(player.volume),
        volume_forced: Some(player.volume_forced),
        repeat: player.repeat.clone(),
        quality_label: player.quality_label.clone(),
        quality_tier: None,
        source_title: None,
        error: None,
        buffering: None,
    }
}

fn fake_view(player: &FakePlayer) -> QueueView {
    QueueView {
        track_ids: fake_catalog()
            .into_iter()
            .map(|track| track.track_id)
            .collect(),
        index: player.index,
        shuffled: Some(player.shuffled),
        source_title: None,
    }
}

fn emit_status(app: &AppHandle, status: &QueueStatus) -> Result<(), EngineError> {
    app.emit(engine::queue_event(), status)
        .map_err(|_| EngineError::new("emit_failed", "falha ao emitir estado da fila", false))
}

async fn refresh_and_emit(app: &AppHandle) -> Result<QueueStatus, EngineError> {
    let status = engine::queue_status_of_pipe().await?;
    emit_status(app, &status)?;
    Ok(status)
}

fn parse_track_id(raw: &str) -> Result<i64, EngineError> {
    raw.trim()
        .parse()
        .map_err(|_| EngineError::new("invalid_request", "track_id inválido", false))
}

fn montar_info(plataforma: &'static str, material: Option<&'static str>) -> ClientInfo {
    ClientInfo {
        version: env!("CARGO_PKG_VERSION"),
        plataforma,
        material,
    }
}

#[tauri::command]
pub fn client_info(material: State<MaterialAplicado>) -> ClientInfo {
    let aplicado = material.0.lock().unwrap_or_else(|erro| erro.into_inner());
    montar_info(std::env::consts::OS, *aplicado)
}

#[tauri::command]
pub async fn auth_status() -> Result<AuthStatus, EngineError> {
    if engine::fake_enabled() {
        return Ok(AuthStatus {
            signed_in: false,
            display_name: None,
        });
    }
    let state = engine::request("auth.status", json!({})).await?;
    Ok(engine::auth_of(&state))
}

fn verification_uri_valida(uri: &str) -> bool {
    let Ok(parsed) = Url::parse(uri) else {
        return false;
    };
    if parsed.scheme() != "https" {
        return false;
    }
    match parsed.host_str() {
        Some("tidal.com") => true,
        Some(host) => host.ends_with(".tidal.com"),
        None => false,
    }
}

fn url_tem_code(url: &Url) -> bool {
    url.query_pairs()
        .any(|(chave, valor)| chave == "code" && !valor.is_empty())
}

#[derive(Debug, PartialEq)]
enum DesfechoAutorizacao {
    Continuar,
    Concluir(String),
    Cancelado,
    Esgotado,
}

fn desfecho_autorizacao(
    janela_aberta: bool,
    url: Option<&Url>,
    decorrido: Duration,
    prazo: Duration,
) -> DesfechoAutorizacao {
    if !janela_aberta {
        return DesfechoAutorizacao::Cancelado;
    }
    if let Some(atual) = url {
        if url_tem_code(atual) {
            return DesfechoAutorizacao::Concluir(atual.to_string());
        }
    }
    if decorrido >= prazo {
        return DesfechoAutorizacao::Esgotado;
    }
    DesfechoAutorizacao::Continuar
}

fn prazo_embutido_valido(expires_in: u64) -> bool {
    (PRAZO_AUTORIZACAO_MIN..=PRAZO_AUTORIZACAO_MAX).contains(&expires_in)
}

fn abrir_janela_auth(app: &AppHandle, uri: &str) -> Result<WebviewWindow, EngineError> {
    fechar_janela_auth(app);
    let destino = Url::parse(uri).map_err(|_| {
        EngineError::new("invalid_request", "endereço de autorização inválido", false)
    })?;
    WebviewWindowBuilder::new(app, JANELA_AUTH, WebviewUrl::External(destino))
        .title(JANELA_AUTH_TITULO)
        .theme(Some(tauri::Theme::Dark))
        .background_color(tauri::window::Color(0, 0, 0, 255))
        .inner_size(JANELA_AUTH_LARGURA, JANELA_AUTH_ALTURA)
        .focused(true)
        .build()
        .map_err(|_| {
            EngineError::new(
                "window_unavailable",
                "não foi possível abrir a janela de autorização",
                true,
            )
        })
}

fn fechar_janela_auth<R: Runtime>(app: &AppHandle<R>) -> bool {
    let Some(janela) = app.get_webview_window(JANELA_AUTH) else {
        return false;
    };
    janela.destroy().is_ok()
}

async fn auth_login_impl(flow: Option<String>, fake: bool) -> Result<AuthChallenge, EngineError> {
    let flow = flow
        .map(|raw| raw.trim().to_owned())
        .filter(|raw| !raw.is_empty())
        .unwrap_or_else(|| String::from("external"));
    if flow != "device" && flow != "external" {
        return Err(EngineError::new(
            "invalid_request",
            "fluxo de login inválido",
            false,
        ));
    }
    if fake {
        return Ok(engine::fake_auth_challenge(&flow));
    }
    let challenge = engine::request("auth.login", json!({"flow": flow})).await?;
    engine::auth_challenge_of(&challenge)
}

#[tauri::command]
pub async fn auth_login(flow: Option<String>) -> Result<AuthChallenge, EngineError> {
    auth_login_impl(flow, engine::fake_enabled()).await
}

async fn auth_complete_impl(
    login_id: String,
    callback_url: String,
) -> Result<AuthStatus, EngineError> {
    if login_id.trim().is_empty() || callback_url.trim().is_empty() {
        return Err(EngineError::new(
            "invalid_request",
            "login_id e callback_url são obrigatórios",
            false,
        ));
    }
    if engine::fake_enabled() {
        return Ok(engine::auth_of(&json!({"logged_in": true})));
    }
    let state = engine::request(
        "auth.complete",
        json!({"login_id": login_id, "callback_url": callback_url}),
    )
    .await?;
    Ok(engine::auth_of(&state))
}

#[tauri::command]
pub async fn auth_complete(
    login_id: String,
    callback_url: String,
) -> Result<AuthStatus, EngineError> {
    auth_complete_impl(login_id, callback_url).await
}

#[tauri::command]
pub async fn auth_complete_colado(
    app: AppHandle,
    login_id: String,
) -> Result<AuthStatus, EngineError> {
    if login_id.trim().is_empty() {
        return Err(EngineError::new(
            "invalid_request",
            "login_id é obrigatório",
            false,
        ));
    }
    let callback_url = app.clipboard().read_text().map_err(|_| {
        EngineError::new(
            "clipboard_unavailable",
            "não foi possível ler a área de transferência",
            false,
        )
    })?;
    auth_complete_impl(login_id, callback_url).await
}

#[tauri::command]
pub async fn auth_autorizar_embutido(
    app: AppHandle,
    login_id: String,
    verification_uri: String,
    expires_in: u64,
) -> Result<AuthStatus, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::auth_of(&json!({"logged_in": true})));
    }

    let login_id = login_id.trim().to_owned();
    if login_id.is_empty() {
        return Err(EngineError::new(
            "invalid_request",
            "login_id é obrigatório",
            false,
        ));
    }
    if !verification_uri_valida(&verification_uri) {
        return Err(EngineError::new(
            "invalid_request",
            "endereço de autorização inválido",
            false,
        ));
    }
    if !prazo_embutido_valido(expires_in) {
        return Err(EngineError::new(
            "invalid_request",
            "prazo de autorização fora da faixa",
            false,
        ));
    }

    abrir_janela_auth(&app, &verification_uri)?;
    let prazo = Duration::from_secs(expires_in);
    let inicio = Instant::now();

    loop {
        let janela = app.get_webview_window(JANELA_AUTH);
        let url = janela.as_ref().and_then(|atual| atual.url().ok());
        let desfecho =
            desfecho_autorizacao(janela.is_some(), url.as_ref(), inicio.elapsed(), prazo);
        match desfecho {
            DesfechoAutorizacao::Continuar => tokio::time::sleep(POLL_AUTH).await,
            DesfechoAutorizacao::Cancelado => {
                return Err(EngineError::new(
                    "auth_cancelled",
                    "janela de autorização fechada",
                    false,
                ));
            }
            DesfechoAutorizacao::Concluir(callback_url) => {
                fechar_janela_auth(&app);
                return auth_complete_impl(login_id, callback_url).await;
            }
            DesfechoAutorizacao::Esgotado => {
                fechar_janela_auth(&app);
                return Err(EngineError::new(
                    "engine_timeout",
                    "o tempo para autorizar acabou",
                    true,
                ));
            }
        }
    }
}

#[tauri::command]
pub fn auth_cancelar_embutido(app: AppHandle) -> Result<(), EngineError> {
    fechar_janela_auth(&app);
    Ok(())
}

#[tauri::command]
pub async fn auth_logout() -> Result<AuthStatus, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::auth_of(&json!({"logged_in": false})));
    }
    engine::request("auth.logout", json!({})).await?;
    Ok(engine::auth_of(&json!({"logged_in": false})))
}

#[tauri::command]
pub async fn catalog_search(query: String) -> Result<CatalogResults, EngineError> {
    if engine::fake_enabled() {
        let needle = query.to_lowercase();
        let tracks = fake_catalog()
            .into_iter()
            .filter(|track| {
                needle.is_empty()
                    || track.title.to_lowercase().contains(&needle)
                    || track.artist_name.to_lowercase().contains(&needle)
            })
            .collect();
        return Ok(CatalogResults { tracks });
    }
    let results = engine::request("search", json!({"query": query, "limit": 20})).await?;
    Ok(engine::catalog_of(&results))
}

#[tauri::command]
pub async fn library_list() -> Result<LibraryResults, EngineError> {
    if engine::fake_enabled() {
        return Ok(LibraryResults {
            tracks: fake_catalog(),
        });
    }
    let results = engine::request(
        "library.query",
        json!({"kind": "tracks", "limit": 50, "offset": 0}),
    )
    .await?;
    Ok(engine::library_of(&results))
}

#[tauri::command]
pub async fn catalog_home(
    feed: Option<String>,
    limit: Option<u32>,
    country: Option<String>,
    locale: Option<String>,
) -> Result<CatalogHomePage, EngineError> {
    let params = engine::catalog_home_params(feed.clone(), limit, country, locale)?;
    if engine::fake_enabled() {
        return engine::fake_catalog_home(feed.as_deref());
    }
    let page = engine::request("catalog.home", params).await?;
    engine::catalog_home_of(&page)
}

#[tauri::command]
pub async fn catalog_album(id: String) -> Result<CatalogDetailPage, EngineError> {
    let params = engine::catalog_detail_params(id)?;
    if engine::fake_enabled() {
        return engine::fake_catalog_album(params.get("id").and_then(|v| v.as_str()).unwrap_or(""));
    }
    let page = engine::request("catalog.album", params).await?;
    engine::catalog_detail_of(&page)
}

#[tauri::command]
pub async fn catalog_artist(
    id: String,
    limit: Option<u32>,
) -> Result<CatalogDetailPage, EngineError> {
    let params = engine::catalog_artist_params(id, limit)?;
    if engine::fake_enabled() {
        return engine::fake_catalog_artist(
            params.get("id").and_then(|v| v.as_str()).unwrap_or(""),
        );
    }
    let page = engine::request("catalog.artist", params).await?;
    engine::catalog_detail_of(&page)
}

#[tauri::command]
pub async fn queue_status(state: State<'_, Mutex<FakePlayer>>) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let player = lock_player(&state)?;
        return status_for(&player);
    }
    engine::queue_status_of_pipe().await
}

#[tauri::command]
pub async fn queue_play(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
    track_id: Option<String>,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            player.is_playing = true;
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    match track_id {
        Some(raw) => {
            let id = parse_track_id(&raw)?;
            engine::request("play", json!({"tracks": [id], "quality": "LOSSLESS"})).await?;
        }
        None => {
            engine::request("resume", json!({})).await?;
        }
    }
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn queue_pause(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            player.is_playing = false;
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    engine::request("pause", json!({})).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn queue_next(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            let catalog = fake_catalog();
            player.index = (player.index + 1) % catalog.len();
            player.position_ms = 0;
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    engine::request("next", json!({})).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn queue_previous(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            if !player.sem_faixa {
                let catalog = fake_catalog();
                player.index = if player.index == 0 {
                    catalog.len().saturating_sub(1)
                } else {
                    player.index - 1
                };
                player.position_ms = 0;
            }
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    engine::request("previous", json!({})).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn queue_stop(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            player.is_playing = false;
            player.position_ms = 0;
            player.sem_faixa = true;
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    engine::request("stop", json!({})).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn player_seek(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
    seconds: f64,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            if !player.sem_faixa && seconds.is_finite() {
                let duration_ms = fake_catalog()
                    .get(player.index)
                    .map(|track| track.duration_ms)
                    .unwrap_or(0);
                let alvo = (seconds.max(0.0) * 1000.0) as u64;
                player.position_ms = alvo.min(duration_ms);
            }
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    engine::request("seek", json!({"seconds": seconds})).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn player_volume(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
    volume: f64,
    force: bool,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            if volume.is_finite() {
                player.volume = volume;
                player.volume_forced = force;
            }
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    engine::request("volume.set", json!({"volume": volume, "force": force})).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn queue_track(track_id: String) -> Result<TrackRef, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::track_ref(&track_id, &json!({})));
    }
    let id = parse_track_id(&track_id)?;
    let body = engine::request("track", json!({"id": id})).await?;
    Ok(engine::track_ref(&track_id, &body))
}

#[tauri::command]
pub async fn queue_shuffle(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
    seed: Option<u32>,
    pivot: Option<i64>,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            player.shuffled = true;
            let _ = (seed, pivot);
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    let mut params = serde_json::Map::new();
    if let Some(seed) = seed {
        params.insert("seed".to_owned(), json!(seed));
    }
    if let Some(pivot) = pivot {
        params.insert("pivot".to_owned(), json!(pivot));
    }
    engine::request("queue.shuffle", serde_json::Value::Object(params)).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn queue_unshuffle(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            player.shuffled = false;
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    engine::request("queue.unshuffle", json!({})).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn repeat_set(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
    mode: String,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            player.repeat = Some(mode);
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    engine::request("repeat.set", json!({"mode": mode})).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn quality_set(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
    quality: String,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            player.quality_label = Some(quality);
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    engine::request("quality.set", json!({"quality": quality})).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn exclusive_set(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
    enabled: bool,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let player = lock_player(&state)?;
        let status = status_for(&player)?;
        drop(player);
        let _ = enabled;
        emit_status(&app, &status)?;
        return Ok(status);
    }
    engine::request("exclusive.set", json!({"enabled": enabled})).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn devices_list() -> Result<Vec<DeviceSummary>, EngineError> {
    if engine::fake_enabled() {
        return Ok(vec![DeviceSummary {
            id: String::from("fake-device"),
            name: String::from("Saída fake"),
            is_default: true,
        }]);
    }
    let listed = engine::request("devices.list", json!({})).await?;
    Ok(engine::devices_of(&listed))
}

#[tauri::command]
pub async fn device_select(app: AppHandle, device_id: String) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        return Err(EngineError::new(
            "invalid_request",
            "seleção de dispositivo indisponível no fake",
            false,
        ));
    }
    engine::request("device.select", json!({"device": device_id})).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn queue_get(state: State<'_, Mutex<FakePlayer>>) -> Result<QueueView, EngineError> {
    if engine::fake_enabled() {
        let player = lock_player(&state)?;
        return Ok(fake_view(&player));
    }
    let snapshot = engine::request("queue.get", json!({})).await?;
    Ok(engine::queue_view_of(&snapshot))
}

#[tauri::command]
pub async fn queue_set(
    app: AppHandle,
    track_ids: Vec<String>,
    index: usize,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        return Err(EngineError::new(
            "invalid_request",
            "montagem de fila indisponível no fake",
            false,
        ));
    }
    let mut tracks = Vec::with_capacity(track_ids.len());
    for raw in &track_ids {
        tracks.push(parse_track_id(raw)?);
    }
    engine::request("queue.set", json!({"tracks": tracks, "index": index})).await?;
    refresh_and_emit(&app).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn montar_info_carrega_plataforma_e_material() {
        let info = montar_info("windows", Some("mica"));

        assert_eq!(info.plataforma, "windows");
        assert_eq!(info.material, Some("mica"));
        assert!(!info.version.is_empty());

        let sem_material = montar_info(std::env::consts::OS, None);

        assert_eq!(sem_material.plataforma, std::env::consts::OS);
        assert_eq!(sem_material.material, None);
    }

    #[tokio::test]
    async fn complete_rejects_empty_login_id_or_callback_url() {
        let empty_id = auth_complete(
            String::new(),
            String::from("https://127.0.0.1:8788/callback"),
        )
        .await
        .expect_err("sem login_id");
        assert_eq!(empty_id.code, "invalid_request");
        let empty_callback = auth_complete(String::from("login-0001"), String::from("  "))
            .await
            .expect_err("sem callback_url");
        assert_eq!(empty_callback.code, "invalid_request");
    }

    #[tokio::test]
    async fn complete_colado_rejeita_area_de_transferencia_vazia() {
        let erro = auth_complete_impl(String::from("login-0001"), String::new())
            .await
            .expect_err("clipboard vazio");
        assert_eq!(erro.code, "invalid_request");
    }

    #[test]
    fn verification_uri_aceita_https_no_dominio_tidal() {
        assert!(verification_uri_valida(
            "https://login.tidal.com/authorize?x=1"
        ));
        assert!(verification_uri_valida("https://auth.tidal.com/callback"));
        assert!(verification_uri_valida("https://tidal.com/device"));
    }

    #[test]
    fn verification_uri_recusa_esquema_e_host_fora() {
        assert!(!verification_uri_valida("http://login.tidal.com/authorize"));
        assert!(!verification_uri_valida(
            "https://login.example.com/authorize"
        ));
        assert!(!verification_uri_valida(
            "https://tidal.com.evil.net/authorize"
        ));
        assert!(!verification_uri_valida("ftp://login.tidal.com/authorize"));
        assert!(!verification_uri_valida("não é url"));
    }

    #[test]
    fn url_de_retorno_captura_callback_com_code() {
        let url = Url::parse("https://127.0.0.1:8788/callback?code=abc123&state=fake")
            .expect("url de teste");

        assert!(url_tem_code(&url));
    }

    #[test]
    fn url_de_retorno_ignora_pagina_sem_code() {
        let autorizacao =
            Url::parse("https://login.tidal.com/authorize?response_type=code").expect("url");
        let limpa = Url::parse("https://login.tidal.com/authorize").expect("url");
        let code_vazio = Url::parse("https://127.0.0.1:8788/callback?code=").expect("url");

        assert!(!url_tem_code(&autorizacao));
        assert!(!url_tem_code(&limpa));
        assert!(!url_tem_code(&code_vazio));
    }

    #[test]
    fn prazo_embutido_aceita_apenas_a_faixa_sa() {
        assert!(prazo_embutido_valido(60));
        assert!(prazo_embutido_valido(300));
        assert!(prazo_embutido_valido(3600));
        assert!(!prazo_embutido_valido(0));
        assert!(!prazo_embutido_valido(59));
        assert!(!prazo_embutido_valido(3601));
        assert!(!prazo_embutido_valido(u64::MAX));
    }

    #[test]
    fn desfecho_conclui_quando_a_url_traz_code() {
        let url = Url::parse("https://127.0.0.1:8788/callback?code=abc123").expect("url");

        assert_eq!(
            desfecho_autorizacao(
                true,
                Some(&url),
                Duration::from_secs(0),
                Duration::from_secs(60)
            ),
            DesfechoAutorizacao::Concluir(String::from(
                "https://127.0.0.1:8788/callback?code=abc123"
            ))
        );
    }

    #[test]
    fn desfecho_cancela_quando_a_janela_fecha() {
        assert_eq!(
            desfecho_autorizacao(false, None, Duration::from_secs(1), Duration::from_secs(60)),
            DesfechoAutorizacao::Cancelado
        );
    }

    #[test]
    fn desfecho_esgota_no_prazo_sem_code() {
        let pagina =
            Url::parse("https://login.tidal.com/authorize?response_type=code").expect("url");

        assert_eq!(
            desfecho_autorizacao(
                true,
                Some(&pagina),
                Duration::from_secs(59),
                Duration::from_secs(60)
            ),
            DesfechoAutorizacao::Continuar
        );
        assert_eq!(
            desfecho_autorizacao(
                true,
                Some(&pagina),
                Duration::from_secs(60),
                Duration::from_secs(60)
            ),
            DesfechoAutorizacao::Esgotado
        );
        assert_eq!(
            desfecho_autorizacao(true, None, Duration::from_secs(61), Duration::from_secs(60)),
            DesfechoAutorizacao::Esgotado
        );
    }

    #[test]
    fn desafio_external_do_fake_e_recusado_pelo_validador() {
        let desafio = engine::fake_auth_challenge("external");

        assert!(!verification_uri_valida(&desafio.verification_uri));
    }

    #[tokio::test]
    async fn login_sem_fluxo_assume_external() {
        let desafio = auth_login_impl(None, true)
            .await
            .expect("desafio padrao do fake");

        assert_eq!(desafio.flow, "external");
    }

    #[tokio::test]
    async fn login_external_devolve_desafio_sem_janela_nem_navegador() {
        let desafio = auth_login_impl(Some(String::from("external")), true)
            .await
            .expect("desafio external do fake");

        assert_eq!(desafio.flow, "external");
        assert!(!desafio.login_id.is_empty());
        assert!(!desafio.verification_uri.is_empty());
    }

    #[test]
    fn shell_nao_embarca_plugin_de_navegador() {
        let crate_plugin = concat!("tauri-plugin-", "opener");
        let abertura = concat!("open", "_url");

        assert!(!include_str!("../../Cargo.toml").contains(crate_plugin));
        assert!(!include_str!("../lib.rs").contains(concat!("tauri_plugin_", "opener")));
        assert!(!include_str!("mod.rs").contains(abertura));
    }

    #[test]
    fn cancelar_embutido_sem_janela_e_idempotente() {
        let app = tauri::test::mock_app();

        assert!(!fechar_janela_auth(app.handle()));
        assert!(!fechar_janela_auth(app.handle()));
    }

    #[test]
    fn cancelar_embutido_fecha_a_janela_aberta() {
        let app = tauri::test::mock_app();
        WebviewWindowBuilder::new(&app, JANELA_AUTH, WebviewUrl::App("index.html".into()))
            .build()
            .expect("janela de teste");
        assert!(app.get_webview_window(JANELA_AUTH).is_some());

        assert!(fechar_janela_auth(app.handle()));
    }
}
