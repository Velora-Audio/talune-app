use std::sync::{Mutex, MutexGuard};

use serde::Serialize;
use serde_json::json;
use tauri::{AppHandle, Emitter, State};

use super::engine::{self, EngineError};

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ClientInfo {
    pub version: &'static str,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AuthStatus {
    pub signed_in: bool,
    pub display_name: Option<String>,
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
pub struct QueueStatus {
    pub track_id: String,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub is_playing: bool,
}

#[derive(Default)]
pub struct FakePlayer {
    index: usize,
    is_playing: bool,
    position_ms: u64,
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
    fake_catalog()
        .get(player.index)
        .map(|track| QueueStatus {
            track_id: track.track_id.clone(),
            position_ms: player.position_ms,
            duration_ms: track.duration_ms,
            is_playing: player.is_playing,
        })
        .ok_or_else(|| EngineError::new("player_empty", "faixa fake fora de alcance", false))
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

#[tauri::command]
pub fn client_info() -> ClientInfo {
    ClientInfo {
        version: env!("CARGO_PKG_VERSION"),
    }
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
