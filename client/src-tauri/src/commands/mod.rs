use std::sync::{Mutex, MutexGuard};

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ClientInfo {
    pub version: &'static str,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AuthStatus {
    pub signed_in: bool,
    pub display_name: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TrackSummary {
    pub track_id: String,
    pub title: String,
    pub artist_name: String,
    pub duration_ms: u64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CatalogResults {
    pub tracks: Vec<TrackSummary>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LibraryResults {
    pub tracks: Vec<TrackSummary>,
}

#[derive(Serialize, Clone)]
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
) -> Result<MutexGuard<'a, FakePlayer>, String> {
    state
        .lock()
        .map_err(|_| String::from("player indisponivel"))
}

fn status_for(player: &FakePlayer) -> Result<QueueStatus, String> {
    fake_catalog()
        .get(player.index)
        .map(|track| QueueStatus {
            track_id: track.track_id.clone(),
            position_ms: player.position_ms,
            duration_ms: track.duration_ms,
            is_playing: player.is_playing,
        })
        .ok_or_else(|| String::from("faixa fake fora de alcance"))
}

fn emit_status(app: &AppHandle, status: &QueueStatus) -> Result<(), String> {
    app.emit("talune://queue-status", status)
        .map_err(|_| String::from("falha ao emitir estado da fila"))
}

#[tauri::command]
pub fn client_info() -> ClientInfo {
    ClientInfo {
        version: env!("CARGO_PKG_VERSION"),
    }
}

#[tauri::command]
pub fn auth_status() -> AuthStatus {
    AuthStatus {
        signed_in: false,
        display_name: None,
    }
}

#[tauri::command]
pub fn catalog_search(query: String) -> CatalogResults {
    let needle = query.to_lowercase();
    let tracks = fake_catalog()
        .into_iter()
        .filter(|track| {
            needle.is_empty()
                || track.title.to_lowercase().contains(&needle)
                || track.artist_name.to_lowercase().contains(&needle)
        })
        .collect();
    CatalogResults { tracks }
}

#[tauri::command]
pub fn library_list() -> LibraryResults {
    LibraryResults {
        tracks: fake_catalog(),
    }
}

#[tauri::command]
pub fn queue_status(state: State<'_, Mutex<FakePlayer>>) -> Result<QueueStatus, String> {
    let player = lock_player(&state)?;
    status_for(&player)
}

#[tauri::command]
pub fn queue_play(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
) -> Result<QueueStatus, String> {
    let status = {
        let mut player = lock_player(&state)?;
        player.is_playing = true;
        status_for(&player)?
    };
    emit_status(&app, &status)?;
    Ok(status)
}

#[tauri::command]
pub fn queue_pause(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
) -> Result<QueueStatus, String> {
    let status = {
        let mut player = lock_player(&state)?;
        player.is_playing = false;
        status_for(&player)?
    };
    emit_status(&app, &status)?;
    Ok(status)
}

#[tauri::command]
pub fn queue_next(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
) -> Result<QueueStatus, String> {
    let status = {
        let mut player = lock_player(&state)?;
        let catalog = fake_catalog();
        player.index = (player.index + 1) % catalog.len();
        player.position_ms = 0;
        status_for(&player)?
    };
    emit_status(&app, &status)?;
    Ok(status)
}
