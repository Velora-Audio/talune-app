use serde::Serialize;
use serde_json::{json, Value};
use talune_protocol::{payloads, playback_states, search_limits};

#[cfg(target_os = "macos")]
use std::sync::{Arc, OnceLock};

#[cfg(target_os = "macos")]
use tokio::sync::broadcast::error::RecvError;

#[cfg(any(windows, target_os = "linux"))]
use std::time::Duration;

#[cfg(any(windows, target_os = "linux"))]
use talune_protocol::ProtocolVersion;

#[cfg(any(windows, target_os = "linux"))]
use std::sync::OnceLock as StdOnceLock;

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
use tauri::{AppHandle, Emitter};

#[cfg(any(windows, target_os = "linux"))]
use talune_engine_pipe::{channel, Client, ClientEvent, Subscription};

use super::commands::{
    AtividadeArtistas, AtividadeMes, AuthChallenge, AuthStatus, CacheLimparResultado,
    CachePodarResultado, CacheTamanho, CatalogAlbumCredits, CatalogAlbumReview, CatalogArtistBio,
    CatalogCreditContributor, CatalogCreditRole, CatalogDetailItem, CatalogDetailPage,
    CatalogDetailSection, CatalogHomeItem, CatalogHomePage, CatalogHomeSection,
    CatalogImageTemplate, CatalogResults, CatalogSuggestion, CollectionFeedEntry,
    CollectionFeedPage, ContaInfo, CoverAnimated, CrossfadeState, DeviceSummary,
    DownloadsRemoveResult, ExplicitAllow, FallbackStatus, LetraLinha, LetraPagina,
    LibraryHistoryEntry, LibraryHistoryPage, LibraryItem, LibraryPage, LibraryRecentAlbumEntry,
    LibraryRecentAlbumsPage, LibraryRecentDay, LibraryRecentEntry, LibrarySaveResult, LibraryStats,
    LibrarySync, PlaylistResultado, QueueSourceDto, QueueStatus, QueueView, ScrobbleChallenge,
    ScrobbleEnabled, ScrobbleStatus, TrackArtistDto, TrackRef, TrackSummary, UploadLancamento,
    UploadsPagina, VideoResultado,
};

#[cfg(any(windows, target_os = "linux"))]
const HELLO_TIMEOUT: Duration = Duration::from_secs(5);
#[cfg(any(windows, target_os = "linux"))]
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
#[cfg(any(windows, target_os = "linux"))]
const SPAWN_RETRY_DELAY: Duration = Duration::from_millis(800);
const CATALOG_HOME_LIMIT_MIN: u32 = 1;
const CATALOG_HOME_LIMIT_MAX: u32 = 100;

const FAKE_ENV: &str = "TALUNE_FAKE";
const EVENT_QUEUE_STATUS: &str = "talune://queue-status";
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
const EVENT_QUEUE_CHANGED: &str = "talune://queue-changed";
#[cfg(any(windows, target_os = "macos", target_os = "linux", test))]
const EVENT_LIBRARY_RECENTS_CHANGED: &str = "talune://library-recents-changed";
#[cfg(any(windows, target_os = "macos", target_os = "linux", test))]
const EVENT_LIBRARY_HISTORY_CHANGED: &str = "talune://library-history-changed";

#[cfg(any(windows, target_os = "macos", target_os = "linux", test))]
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct QueueChanged {
    pub length: usize,
    pub index: usize,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct EngineError {
    pub code: String,
    pub message: String,
    pub retryable: bool,
}

impl EngineError {
    pub fn new(code: impl Into<String>, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            retryable,
        }
    }

    fn unavailable(message: impl Into<String>) -> Self {
        Self::new("engine_unavailable", message, true)
    }

    #[cfg(any(windows, target_os = "linux"))]
    fn timeout() -> Self {
        Self::new(
            "engine_timeout",
            "engine não respondeu dentro do prazo",
            true,
        )
    }

    pub(crate) fn protocol(message: impl Into<String>) -> Self {
        Self::new("engine_protocol", message, false)
    }

    #[cfg(any(windows, target_os = "linux"))]
    fn from_wire(error: &Value) -> Self {
        let code = error
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or("engine_error");
        let message = error
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("erro no engine");
        let retryable = error
            .get("retryable")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        Self::new(code, message, retryable)
    }
}

pub fn fake_enabled() -> bool {
    std::env::var(FAKE_ENV).is_ok_and(|value| value.trim() == "1")
}

pub fn queue_event() -> &'static str {
    EVENT_QUEUE_STATUS
}

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
pub fn queue_changed_event() -> &'static str {
    EVENT_QUEUE_CHANGED
}

#[cfg(any(windows, target_os = "macos", target_os = "linux", test))]
pub fn queue_changed_of(params: &Value) -> Option<QueueChanged> {
    let length = params.get("length")?.as_u64()? as usize;
    let index = params.get("index")?.as_u64()? as usize;
    Some(QueueChanged { length, index })
}

#[cfg(any(windows, target_os = "macos", target_os = "linux", test))]
pub fn library_event(method: &str, params: &Value) -> Option<(&'static str, Value)> {
    if method == talune_protocol::events::LIBRARY_RECENTS_CHANGED {
        Some((EVENT_LIBRARY_RECENTS_CHANGED, params.clone()))
    } else if method == talune_protocol::events::LIBRARY_HISTORY_CHANGED {
        Some((EVENT_LIBRARY_HISTORY_CHANGED, params.clone()))
    } else {
        None
    }
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn observes_play(method: &str) -> bool {
    method == talune_protocol::events::TRACK_STARTED
        || method == talune_protocol::events::TRACK_ENDED
}

#[cfg(target_os = "macos")]
static MAC_ENGINE: OnceLock<Arc<taluned_win::MacEngine>> = OnceLock::new();

#[cfg(target_os = "macos")]
pub fn install_mac_engine() -> Result<(), EngineError> {
    let engine =
        tauri::async_runtime::block_on(taluned_win::MacEngine::start()).map_err(|error| {
            EngineError::unavailable(format!("engine macOS não iniciou: {error:#}"))
        })?;
    MAC_ENGINE
        .set(Arc::new(engine))
        .map_err(|_| EngineError::unavailable("engine macOS já instalado"))
}

#[cfg(target_os = "macos")]
pub fn spawn_mac_bridge(app: AppHandle) {
    let Some(engine) = MAC_ENGINE.get().map(Arc::clone) else {
        return;
    };
    let player = engine.player().clone();
    let dispatcher = engine.dispatcher().clone();
    let mut player_events = player.subscribe();
    let mut library_events = dispatcher.subscribe_events();
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::select! {
                received = player_events.recv() => match received {
                    Ok(event) => {
                        if observes_play(event.method()) {
                            let dispatcher = dispatcher.clone();
                            let observed = event.clone();
                            let _ = tauri::async_runtime::spawn_blocking(move || {
                                dispatcher.observe_player_event(&observed);
                            })
                            .await;
                        }
                        if let Ok(wire) = dispatcher.wire_event(&event) {
                            forward_event(&app, &wire.method, &wire.params);
                        }
                    }
                    Err(RecvError::Lagged(_)) => refresh_status(&app).await,
                    Err(RecvError::Closed) => break,
                },
                received = library_events.recv() => match received {
                    Ok(event) => forward_event(&app, &event.method, &event.params),
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => break,
                },
            }
        }
    });
}

#[cfg(target_os = "macos")]
async fn refresh_status(app: &AppHandle) {
    let Ok(value) = request("status", json!({})).await else {
        return;
    };
    let Ok(status) = queue_status_of(&value) else {
        return;
    };
    remember_status(&status);
    let _ = app.emit(queue_event(), &status);
}

#[cfg(any(windows, target_os = "linux"))]
static PIPE_CLIENT: StdOnceLock<talune_engine_pipe::ClientHandle> = StdOnceLock::new();

#[cfg(any(windows, target_os = "linux"))]
fn pipe_subscription() -> Subscription {
    Subscription::only([
        "playback", "track", "position", "queue", "device", "output", "library",
    ])
}

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
static LAST_STATUS: std::sync::Mutex<Option<QueueStatus>> = std::sync::Mutex::new(None);

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
fn forward_event(app: &AppHandle, method: &str, params: &Value) {
    crate::trace::pipe_event(method, params);
    if let Some((event, payload)) = library_event(method, params) {
        let _ = app.emit(event, &payload);
    }
    if method == talune_protocol::events::QUEUE_CHANGED {
        if let Some(changed) = queue_changed_of(params) {
            let _ = app.emit(queue_changed_event(), &changed);
        }
    }
    let mut guard = LAST_STATUS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(next) = merge_event(guard.as_ref(), method, params) {
        *guard = Some(next.clone());
        let _ = app.emit(queue_event(), &next);
    }
}

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
pub fn remember_status(status: &QueueStatus) {
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    {
        let mut guard = LAST_STATUS.lock().unwrap_or_else(|e| e.into_inner());
        *guard = Some(status.clone());
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = status;
    }
}

#[cfg(any(windows, target_os = "linux"))]
pub fn ensure_event_loop(app: AppHandle) {
    if PIPE_CLIENT.get().is_some() {
        return;
    }
    let app_for_sink = app.clone();
    let (handle, commands) = channel();
    if PIPE_CLIENT.set(handle).is_err() {
        return;
    }
    tauri::async_runtime::spawn(async move {
        let sink: talune_engine_pipe::Sink = Box::new(move |event| match event {
            ClientEvent::Event { method, params, .. } => {
                forward_event(&app_for_sink, &method, &params);
            }
            ClientEvent::Snapshot(snapshot) => {
                crate::trace::pipe_event("snapshot", &Value::Null);
                if let Some(status) = snapshot.state.get("status") {
                    if let Ok(dto) = queue_status_of(status) {
                        remember_status(&dto);
                        let _ = app_for_sink.emit(queue_event(), &dto);
                    }
                }
            }
            ClientEvent::Lost | ClientEvent::Offline { .. } => {
                crate::trace::pipe_event("engine_offline", &Value::Null);
                ensure_engine_spawned();
            }
            _ => {}
        });
        #[cfg(windows)]
        let connector = talune_engine_pipe::PipeConnector::new();
        #[cfg(target_os = "linux")]
        let connector = match talune_engine_pipe::UnixConnector::new() {
            Ok(connector) => connector,
            Err(_) => return,
        };
        Client::new(connector)
            .with_subscription(pipe_subscription())
            .run(commands, sink)
            .await;
    });
}

#[cfg(windows)]
const EXIT_STOP_BUDGET: Duration = Duration::from_millis(500);

#[cfg(windows)]
pub fn shutdown_engine() {
    if !fake_enabled() {
        let _ = tauri::async_runtime::block_on(async {
            tokio::time::timeout(
                EXIT_STOP_BUDGET,
                request(talune_protocol::methods::STOP, json!({})),
            )
            .await
        });
    }
    talune_engine_pipe::stop_and_shutdown();
}

#[cfg(any(windows, target_os = "linux"))]
fn ensure_engine_spawned() {
    if !fake_enabled() {
        let _ = talune_engine_pipe::try_start();
    }
}

#[cfg(windows)]
pub fn assign_windows_job() {
    use windows::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_BASIC_LIMIT_INFORMATION,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    use windows::Win32::System::Threading::GetCurrentProcess;

    let job = match unsafe { CreateJobObjectW(None, None) } {
        Ok(job) => job,
        Err(error) => {
            eprintln!("talune-client: CreateJobObjectW: {error}");
            return;
        }
    };
    let info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION {
        BasicLimitInformation: JOBOBJECT_BASIC_LIMIT_INFORMATION {
            LimitFlags: JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            ..JOBOBJECT_BASIC_LIMIT_INFORMATION::default()
        },
        ..JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default()
    };
    let limites = unsafe {
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    };
    if let Err(error) = limites {
        eprintln!("talune-client: SetInformationJobObject: {error}");
        return;
    }
    let atual = unsafe { GetCurrentProcess() };
    if let Err(error) = unsafe { AssignProcessToJobObject(job, atual) } {
        eprintln!("talune-client: AssignProcessToJobObject: {error}");
    }
}

#[cfg(target_os = "macos")]
pub fn shutdown_engine() {
    if fake_enabled() {
        return;
    }
    if let Some(engine) = MAC_ENGINE.get() {
        engine.player().stop();
    }
}

#[cfg(target_os = "linux")]
pub fn shutdown_engine() {
    talune_engine_pipe::stop_and_shutdown();
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
pub fn shutdown_engine() {}

pub async fn request(method: &str, params: Value) -> Result<Value, EngineError> {
    #[cfg(windows)]
    {
        pipe_request(method, params).await
    }
    #[cfg(target_os = "linux")]
    {
        pipe_request(method, params).await
    }
    #[cfg(target_os = "macos")]
    {
        let engine = MAC_ENGINE
            .get()
            .ok_or_else(|| EngineError::unavailable("engine macOS ainda não iniciou"))?;
        engine
            .dispatch(method, &params)
            .await
            .map_err(|error| EngineError::new(error.code, error.message, error.retryable))
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = (method, params);
        Err(EngineError::unavailable(
            "pipe do engine disponível só no Windows/Linux",
        ))
    }
}

pub async fn queue_status_of_pipe() -> Result<QueueStatus, EngineError> {
    let status = queue_status_of(&request("status", json!({})).await?)?;
    remember_status(&status);
    Ok(status)
}

pub fn queue_status_of(status: &Value) -> Result<QueueStatus, EngineError> {
    let playing = status
        .get("status")
        .and_then(Value::as_str)
        .is_some_and(|state| state == playback_states::PLAYING);
    let track_id = status
        .get("track_id")
        .and_then(Value::as_i64)
        .map(|id| id.to_string())
        .unwrap_or_default();
    let position_ms = status
        .get("position_ms")
        .and_then(Value::as_u64)
        .ok_or_else(|| EngineError::protocol("status sem position_ms"))?;
    let duration_ms = status
        .get("duration_ms")
        .and_then(Value::as_u64)
        .ok_or_else(|| EngineError::protocol("status sem duration_ms"))?;
    Ok(QueueStatus {
        track_id,
        position_ms,
        duration_ms,
        is_playing: playing,
        volume: status.get("volume").and_then(Value::as_f64),
        volume_forced: status.get("volume_forced").and_then(Value::as_bool),
        muted: status.get("muted").and_then(Value::as_bool),
        quality_requested: text_field(status, "quality_requested"),
        volume_locked: status.get("volume_locked").and_then(Value::as_bool),
        volume_lock_reason: text_field(status, "volume_lock_reason"),
        repeat: text_field(status, "repeat"),
        quality_label: text_field(status, "quality_label"),
        quality_tier: text_field(status, "quality_tier"),
        mode: text_field(status, "mode"),
        device_id: text_field(status, "device_id"),
        fallback: fallback_status(status.get("fallback")),
        source: source_field(status, "source"),
        error: text_field(status, "error"),
        buffering: status.get("buffering").and_then(Value::as_bool),
        saved: status.get("saved").and_then(Value::as_bool),
    })
}

fn fallback_status(value: Option<&Value>) -> Option<FallbackStatus> {
    let valor = value?;
    Some(FallbackStatus {
        requested_mode: valor
            .get("requested_mode")
            .and_then(Value::as_str)?
            .to_owned(),
        mode: valor.get("mode").and_then(Value::as_str)?.to_owned(),
        code: valor.get("code").and_then(Value::as_str)?.to_owned(),
    })
}

#[cfg(any(windows, target_os = "macos", target_os = "linux", test))]
pub fn apply_playback_state(base: &QueueStatus, params: &Value) -> QueueStatus {
    let is_playing = params
        .get("status")
        .and_then(Value::as_str)
        .map(|state| state == playback_states::PLAYING)
        .unwrap_or(base.is_playing);
    let position_ms = params
        .get("position_ms")
        .and_then(Value::as_u64)
        .unwrap_or(base.position_ms);
    let duration_ms = params
        .get("duration_ms")
        .and_then(Value::as_u64)
        .unwrap_or(base.duration_ms);
    let repeat = params
        .get("repeat")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or_else(|| base.repeat.clone());
    let source = source_field(params, "source").or_else(|| base.source.clone());
    let buffering = params
        .get("buffering")
        .and_then(Value::as_bool)
        .or(base.buffering);
    let volume = params.get("volume").and_then(Value::as_f64).or(base.volume);
    let muted = params.get("muted").and_then(Value::as_bool).or(base.muted);
    QueueStatus {
        track_id: base.track_id.clone(),
        position_ms,
        duration_ms,
        is_playing,
        volume,
        volume_forced: base.volume_forced,
        muted,
        quality_requested: base.quality_requested.clone(),
        volume_locked: base.volume_locked,
        volume_lock_reason: base.volume_lock_reason.clone(),
        repeat,
        quality_label: base.quality_label.clone(),
        quality_tier: base.quality_tier.clone(),
        mode: base.mode.clone(),
        device_id: base.device_id.clone(),
        fallback: base.fallback.clone(),
        source,
        error: base.error.clone(),
        buffering,
        saved: base.saved,
    }
}

#[cfg(any(windows, target_os = "macos", target_os = "linux", test))]
pub fn apply_position(base: &QueueStatus, params: &Value) -> QueueStatus {
    QueueStatus {
        track_id: base.track_id.clone(),
        position_ms: params
            .get("position_ms")
            .and_then(Value::as_u64)
            .unwrap_or(base.position_ms),
        duration_ms: params
            .get("duration_ms")
            .and_then(Value::as_u64)
            .unwrap_or(base.duration_ms),
        is_playing: base.is_playing,
        volume: base.volume,
        volume_forced: base.volume_forced,
        muted: base.muted,
        quality_requested: base.quality_requested.clone(),
        volume_locked: base.volume_locked,
        volume_lock_reason: base.volume_lock_reason.clone(),
        repeat: base.repeat.clone(),
        quality_label: base.quality_label.clone(),
        quality_tier: base.quality_tier.clone(),
        mode: base.mode.clone(),
        device_id: base.device_id.clone(),
        fallback: base.fallback.clone(),
        source: base.source.clone(),
        error: base.error.clone(),
        buffering: base.buffering,
        saved: base.saved,
    }
}

#[cfg(any(windows, target_os = "macos", target_os = "linux", test))]
pub fn apply_track_started(base: &QueueStatus, params: &Value) -> QueueStatus {
    let track_id = params
        .get("track_id")
        .and_then(Value::as_i64)
        .map(|id| id.to_string())
        .unwrap_or_default();
    let duration_ms = params
        .get("duration_ms")
        .and_then(Value::as_u64)
        .unwrap_or(base.duration_ms);
    QueueStatus {
        track_id,
        position_ms: 0,
        duration_ms,
        is_playing: true,
        volume: base.volume,
        volume_forced: base.volume_forced,
        muted: base.muted,
        quality_requested: base.quality_requested.clone(),
        volume_locked: base.volume_locked,
        volume_lock_reason: base.volume_lock_reason.clone(),
        repeat: base.repeat.clone(),
        quality_label: params
            .get("quality_label")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .or_else(|| base.quality_label.clone()),
        quality_tier: params
            .get("quality_tier")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .or_else(|| base.quality_tier.clone()),
        mode: base.mode.clone(),
        device_id: base.device_id.clone(),
        fallback: base.fallback.clone(),
        source: base.source.clone(),
        error: None,
        buffering: params.get("buffering").and_then(Value::as_bool),
        saved: params.get("saved").and_then(Value::as_bool),
    }
}

#[cfg(any(windows, target_os = "macos", target_os = "linux", test))]
pub fn apply_event(base: &QueueStatus, method: &str, params: &Value) -> Option<QueueStatus> {
    if method == talune_protocol::events::PLAYBACK_STATE {
        Some(apply_playback_state(base, params))
    } else if method == talune_protocol::events::POSITION {
        Some(apply_position(base, params))
    } else if method == talune_protocol::events::TRACK_STARTED {
        Some(apply_track_started(base, params))
    } else if method == talune_protocol::events::TRACK_ENDED {
        let mut next = base.clone();
        if params.get("completed").and_then(Value::as_bool) == Some(true) {
            next.is_playing = false;
        }
        Some(next)
    } else if method == talune_protocol::events::OUTPUT_FALLBACK {
        let mut next = base.clone();
        if let Some(mode) = params.get("mode").and_then(Value::as_str) {
            next.mode = Some(mode.to_owned());
        }
        next.fallback = fallback_status(Some(params));
        Some(next)
    } else if method == talune_protocol::events::DEVICE_RECOVERED {
        let mut next = base.clone();
        if let Some(device_id) = params.get("device_id").and_then(Value::as_str) {
            next.device_id = Some(device_id.to_owned());
        }
        if let Some(mode) = params.get("mode").and_then(Value::as_str) {
            next.mode = Some(mode.to_owned());
        }
        next.error = None;
        Some(next)
    } else if method == talune_protocol::events::DEVICE_LOST {
        Some(base.clone())
    } else {
        None
    }
}

#[cfg(any(windows, target_os = "macos", target_os = "linux", test))]
pub fn merge_event(
    remembered: Option<&QueueStatus>,
    method: &str,
    params: &Value,
) -> Option<QueueStatus> {
    match remembered {
        Some(base) => apply_event(base, method, params),
        None if method == talune_protocol::events::TRACK_STARTED => {
            apply_event(&QueueStatus::default(), method, params)
        }
        None => None,
    }
}

pub fn track_ref(track_id: &str, body: &Value) -> TrackRef {
    let detail = serde_json::from_value::<payloads::TrackDetail>(body.clone()).ok();
    match detail {
        Some(detail) => TrackRef {
            track_id: track_id.to_owned(),
            title: texto_presente(detail.title),
            artist: texto_presente(detail.artist),
            album: texto_presente(detail.album),
            artist_id: texto_presente(detail.artist_id),
            album_id: texto_presente(detail.album_id),
            artists: detail
                .artists
                .into_iter()
                .filter_map(|artista| {
                    let id = texto_presente(Some(artista.id))?;
                    let name = texto_presente(Some(artista.name))?;
                    Some(TrackArtistDto { id, name })
                })
                .collect(),
            image_id: texto_presente(detail.image_id),
            images: detail.images.map(catalog_home_images),
            duration_ms: detail.duration_ms,
            qualities: detail
                .qualities
                .into_iter()
                .filter_map(|q| texto_presente(Some(q)))
                .collect(),
        },
        None => TrackRef {
            track_id: track_id.to_owned(),
            title: None,
            artist: None,
            album: None,
            artist_id: None,
            album_id: None,
            artists: Vec::new(),
            image_id: None,
            images: None,
            duration_ms: None,
            qualities: Vec::new(),
        },
    }
}

pub fn queue_view_of(snapshot: &Value) -> QueueView {
    let track_ids = snapshot
        .get("tracks")
        .and_then(Value::as_array)
        .map(|tracks| {
            tracks
                .iter()
                .filter_map(|track| track.as_i64().map(|id| id.to_string()))
                .collect()
        })
        .unwrap_or_default();
    let index = snapshot.get("index").and_then(Value::as_u64).unwrap_or(0) as usize;
    let source = snapshot.get("source");
    QueueView {
        track_ids,
        index,
        shuffled: snapshot.get("shuffled").and_then(Value::as_bool),
        source: source_field(snapshot, "source"),
        source_title: source
            .and_then(|source| source.get("title"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        source_kind: source
            .and_then(|source| source.get("kind"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        source_item_type: source
            .and_then(|source| source.get("item_type"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        source_item_id: source
            .and_then(|source| source.get("item_id"))
            .and_then(Value::as_str)
            .map(str::to_owned),
    }
}

pub fn devices_of(listed: &Value) -> Vec<DeviceSummary> {
    listed
        .as_array()
        .map(|devices| {
            devices
                .iter()
                .filter_map(|device| {
                    let id = device.get("id").and_then(Value::as_str)?;
                    let name = device.get("name").and_then(Value::as_str)?;
                    Some(DeviceSummary {
                        id: id.to_owned(),
                        name: name.to_owned(),
                        is_default: device
                            .get("is_default")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn text_field(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn source_field(value: &Value, key: &str) -> Option<QueueSourceDto> {
    let source = value.get(key)?;
    Some(QueueSourceDto {
        kind: text_field(source, "kind")?,
        title: text_field(source, "title")?,
        item_type: text_field(source, "item_type"),
        item_id: text_field(source, "item_id"),
    })
}

pub fn catalog_of(results: &Value) -> CatalogResults {
    let tracks = results
        .get("tracks")
        .and_then(Value::as_array)
        .map(|entries| entries.iter().map(search_track).collect())
        .unwrap_or_default();
    let albums = results
        .get("albums")
        .and_then(Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .map(|entry| search_detail_item("album", entry))
                .collect()
        })
        .unwrap_or_default();
    let artists = results
        .get("artists")
        .and_then(Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .map(|entry| search_detail_item("artist", entry))
                .collect()
        })
        .unwrap_or_default();
    let playlists = results
        .get("playlists")
        .and_then(Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .map(|entry| search_detail_item("playlist", entry))
                .collect()
        })
        .unwrap_or_default();
    let top = results
        .get("top")
        .filter(|value| !value.is_null())
        .map(|entry| {
            let kind = entry
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or("track")
                .to_ascii_lowercase();
            let item_type = match kind.as_str() {
                "album" => "album",
                "artist" => "artist",
                "playlist" => "playlist",
                _ => "track",
            };
            search_detail_item(item_type, entry)
        });
    let images = results
        .get("images")
        .and_then(|value| serde_json::from_value::<payloads::ImageTemplate>(value.clone()).ok())
        .map(catalog_home_images)
        .or_else(|| {
            Some(CatalogImageTemplate {
                url: String::from("https://resources.tidal.com/images/{id}/{size}x{size}.jpg"),
                sizes: vec![80, 160, 320, 480, 640, 750, 1080, 1280],
            })
        });
    CatalogResults {
        tracks,
        albums,
        artists,
        playlists,
        top,
        images,
        total_tracks: results
            .get("total_tracks")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        total_albums: results
            .get("total_albums")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        total_artists: results
            .get("total_artists")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        total_playlists: results
            .get("total_playlists")
            .and_then(Value::as_u64)
            .unwrap_or(0),
    }
}

fn search_detail_item(item_type: &str, entry: &Value) -> CatalogDetailItem {
    let raw_subtitle = text_field(entry, "subtitle")
        .filter(|text| !text.trim().is_empty() && text.trim() != "artist");
    CatalogDetailItem {
        video_cover_id: None,
        item_type: item_type.to_owned(),
        id: text_field(entry, "id").unwrap_or_default(),
        title: text_field(entry, "title").unwrap_or_default(),
        subtitle: raw_subtitle,
        image_id: text_field(entry, "image_id")
            .filter(|id| !id.trim().is_empty() && !id.contains("://")),
        quality: text_field(entry, "quality"),
        quality_tier: text_field(entry, "quality_tier"),
        duration_ms: entry.get("duration_ms").and_then(Value::as_u64),
        track_number: None,
        volume_number: None,
        release_date: None,
        item_count: None,
        explicit: entry.get("explicit").and_then(Value::as_bool),
        available: Some(true),
        artist_id: text_field(entry, "artist_id"),
        album_id: text_field(entry, "album_id"),
        description: None,
    }
}

pub fn fake_catalog_search(
    query: &str,
    scope: Option<&str>,
    types: Option<&[String]>,
) -> CatalogResults {
    let needle = query.trim().to_lowercase();
    let biblioteca = scope == Some("library");
    let wants = |kind: &str| {
        (!biblioteca || kind == "tracks")
            && types
                .filter(|list| !list.is_empty())
                .is_none_or(|list| list.iter().any(|t| t == kind))
    };
    let all_tracks = vec![
        TrackSummary {
            track_id: String::from("fake-trk-01"),
            title: String::from("Fio de Luz"),
            artist_name: String::from("Íris Cobalto — Maré de Vidro"),
            duration_ms: 252_000,
            image_id: Some(String::from("alb/fake-01")),
            quality: Some(String::from("LOSSLESS")),
            quality_tier: None,
            explicit: Some(false),
            artist_id: Some(String::from("fake-art-01")),
            album_id: Some(String::from("fake-alb-01")),
        },
        TrackSummary {
            track_id: String::from("fake-trk-02"),
            title: String::from("Maré de Vidro"),
            artist_name: String::from("Íris Cobalto — Maré de Vidro"),
            duration_ms: 303_000,
            image_id: Some(String::from("alb/fake-01")),
            quality: Some(String::from("LOSSLESS")),
            quality_tier: None,
            explicit: Some(false),
            artist_id: Some(String::from("fake-art-01")),
            album_id: Some(String::from("fake-alb-01")),
        },
        TrackSummary {
            track_id: String::from("fake-trk-05"),
            title: String::from("Horizonte"),
            artist_name: String::from("Íris Cobalto — Poeira Fina"),
            duration_ms: 194_000,
            image_id: Some(String::from("alb/fake-03")),
            quality: Some(String::from("HI_RES_LOSSLESS")),
            quality_tier: None,
            explicit: Some(false),
            artist_id: Some(String::from("fake-art-01")),
            album_id: Some(String::from("fake-alb-03")),
        },
    ];
    let all_albums = vec![
        CatalogDetailItem {
            video_cover_id: None,
            item_type: String::from("album"),
            id: String::from("fake-alb-01"),
            title: String::from("Maré de Vidro"),
            subtitle: Some(String::from("Íris Cobalto")),
            image_id: Some(String::from("alb/fake-01")),
            quality: Some(String::from("HI_RES_LOSSLESS")),
            quality_tier: None,
            duration_ms: Some(1_243_000),
            track_number: None,
            volume_number: None,
            release_date: Some(String::from("2026-03-15")),
            item_count: Some(5),
            explicit: Some(false),
            available: Some(true),
            artist_id: Some(String::from("fake-art-01")),
            album_id: None,
            description: None,
        },
        CatalogDetailItem {
            video_cover_id: None,
            item_type: String::from("album"),
            id: String::from("fake-alb-02"),
            title: String::from("Cidade Submersa"),
            subtitle: Some(String::from("Íris Cobalto")),
            image_id: Some(String::from("alb/fake-02")),
            quality: Some(String::from("LOSSLESS")),
            quality_tier: None,
            duration_ms: None,
            track_number: None,
            volume_number: None,
            release_date: Some(String::from("2025-06-20")),
            item_count: Some(8),
            explicit: Some(false),
            available: Some(true),
            artist_id: Some(String::from("fake-art-01")),
            album_id: None,
            description: None,
        },
    ];
    let all_artists = vec![
        CatalogDetailItem {
            video_cover_id: None,
            item_type: String::from("artist"),
            id: String::from("fake-art-01"),
            title: String::from("Íris Cobalto"),
            subtitle: None,
            image_id: Some(String::from("art/fake-01")),
            quality: None,
            quality_tier: None,
            duration_ms: None,
            track_number: None,
            volume_number: None,
            release_date: None,
            item_count: None,
            explicit: None,
            available: Some(true),
            artist_id: None,
            album_id: None,
            description: None,
        },
        CatalogDetailItem {
            video_cover_id: None,
            item_type: String::from("artist"),
            id: String::from("fake-art-02"),
            title: String::from("Téo Vento"),
            subtitle: None,
            image_id: Some(String::from("art/fake-02")),
            quality: None,
            quality_tier: None,
            duration_ms: None,
            track_number: None,
            volume_number: None,
            release_date: None,
            item_count: None,
            explicit: None,
            available: Some(true),
            artist_id: None,
            album_id: None,
            description: None,
        },
    ];
    let all_playlists = vec![CatalogDetailItem {
        video_cover_id: None,
        item_type: String::from("playlist"),
        id: String::from("fake-pl-01"),
        title: String::from("Íris Cobalto: Rádio"),
        subtitle: Some(String::from("TIDAL")),
        image_id: Some(String::from("pl/fake-01")),
        quality: None,
        quality_tier: None,
        duration_ms: None,
        track_number: None,
        volume_number: None,
        release_date: None,
        item_count: Some(50),
        explicit: Some(false),
        available: Some(true),
        artist_id: None,
        album_id: None,
        description: None,
    }];
    let matches_text = |title: &str, subtitle: Option<&str>| {
        needle.is_empty()
            || title.to_lowercase().contains(&needle)
            || subtitle.is_some_and(|sub| sub.to_lowercase().contains(&needle))
    };
    let tracks: Vec<TrackSummary> = if wants("tracks") {
        all_tracks
            .into_iter()
            .filter(|t| matches_text(&t.title, Some(&t.artist_name)))
            .collect()
    } else {
        Vec::new()
    };
    let albums: Vec<CatalogDetailItem> = if wants("albums") {
        all_albums
            .into_iter()
            .filter(|a| matches_text(&a.title, a.subtitle.as_deref()))
            .collect()
    } else {
        Vec::new()
    };
    let artists: Vec<CatalogDetailItem> = if wants("artists") {
        all_artists
            .into_iter()
            .filter(|a| matches_text(&a.title, a.subtitle.as_deref()))
            .collect()
    } else {
        Vec::new()
    };
    let playlists: Vec<CatalogDetailItem> = if wants("playlists") {
        all_playlists
            .into_iter()
            .filter(|p| matches_text(&p.title, p.subtitle.as_deref()))
            .collect()
    } else {
        Vec::new()
    };
    let top = if biblioteca {
        tracks.first().map(|track| CatalogDetailItem {
            video_cover_id: None,
            item_type: String::from("track"),
            id: track.track_id.clone(),
            title: track.title.clone(),
            subtitle: Some(track.artist_name.clone()),
            image_id: track.image_id.clone(),
            quality: track.quality.clone(),
            quality_tier: track.quality_tier.clone(),
            duration_ms: Some(track.duration_ms),
            track_number: None,
            volume_number: None,
            release_date: None,
            item_count: None,
            explicit: track.explicit,
            available: Some(true),
            artist_id: track.artist_id.clone(),
            album_id: track.album_id.clone(),
            description: None,
        })
    } else {
        artists
            .first()
            .cloned()
            .or_else(|| albums.first().cloned())
            .or_else(|| playlists.first().cloned())
    };
    CatalogResults {
        total_tracks: tracks.len() as u64,
        total_albums: albums.len() as u64,
        total_artists: artists.len() as u64,
        total_playlists: playlists.len() as u64,
        tracks,
        albums,
        artists,
        playlists,
        top,
        images: Some(CatalogImageTemplate {
            url: String::from("https://images.example/images/{id}/{size}x{size}.jpg"),
            sizes: vec![80, 160, 320, 640, 1280],
        }),
    }
}

pub fn fake_catalog_playlist(id: &str) -> Result<CatalogDetailPage, EngineError> {
    let fake_id = if id.is_empty() { "fake-pl-01" } else { id };
    let mut page = fake_catalog_album(fake_id)?;
    if let Some(item) = page.item.as_mut() {
        item.item_type = String::from("playlist");
        item.title = String::from("Íris Cobalto: Rádio");
        item.subtitle = Some(String::from("TIDAL"));
        item.image_id = Some(String::from("pl/fake-01"));
    }
    Ok(page)
}

pub fn library_page_of(page: &Value) -> Result<LibraryPage, EngineError> {
    let page: payloads::LibraryQueryResult = serde_json::from_value(page.clone())
        .map_err(|_| EngineError::protocol("library.query fora do contrato"))?;
    Ok(LibraryPage {
        items: page.items.into_iter().map(library_item).collect(),
        total: page.total,
    })
}

pub fn library_save_result_of(value: &Value) -> Result<LibrarySaveResult, EngineError> {
    let result: payloads::LibrarySaveResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("library.save fora do contrato"))?;
    Ok(LibrarySaveResult {
        kind: result.kind,
        id: result.id,
        saved: result.saved,
    })
}

pub fn fake_library_save_result(kind: &str, id: &str, saved: bool) -> LibrarySaveResult {
    LibrarySaveResult {
        kind: kind.to_owned(),
        id: id.to_owned(),
        saved,
    }
}

pub fn library_history_of(value: &Value) -> Result<LibraryHistoryPage, EngineError> {
    let result: payloads::LibraryHistoryResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("library.history fora do contrato"))?;
    Ok(LibraryHistoryPage {
        items: result
            .items
            .into_iter()
            .map(|entry| LibraryHistoryEntry {
                play_id: entry.play_id,
                track_id: entry.track_id.to_string(),
                title: entry.title,
                artist: entry.artist,
                album: entry.album,
                album_id: entry.album_id,
                image_id: entry.image_id,
                duration_ms: entry.duration_ms,
                played_at: entry.played_at,
            })
            .collect(),
        next_cursor: result.next_cursor,
    })
}

pub fn library_recent_albums_of(value: &Value) -> Result<LibraryRecentAlbumsPage, EngineError> {
    let result: payloads::LibraryRecentAlbumsResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("library.recentAlbums fora do contrato"))?;
    Ok(LibraryRecentAlbumsPage {
        items: result
            .items
            .into_iter()
            .map(|entry| LibraryRecentAlbumEntry {
                album: library_item(entry.album),
                album_saved: entry.album_saved,
                added_at: entry.added_at,
                tracks: entry.tracks.into_iter().map(library_item).collect(),
            })
            .collect(),
        total: result.total,
    })
}

pub fn library_recents_of(value: &Value) -> Result<Vec<LibraryRecentDay>, EngineError> {
    let result: payloads::LibraryRecentsResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("library.recents fora do contrato"))?;
    Ok(result
        .days
        .into_iter()
        .map(|day| LibraryRecentDay {
            date: day.date,
            entries: day
                .entries
                .into_iter()
                .map(|entry| LibraryRecentEntry {
                    kind: entry.kind,
                    title: entry.title,
                    subtitle: entry.subtitle,
                    item_type: entry.item_type,
                    item_id: entry.item_id,
                    image_id: entry.image_id,
                    play_count: entry.play_count,
                    last_played_at: entry.last_played_at,
                })
                .collect(),
        })
        .collect())
}

fn library_item(item: payloads::CatalogItem) -> LibraryItem {
    LibraryItem {
        item_type: item.item_type,
        id: item.id,
        title: item.title,
        subtitle: item.subtitle,
        image_id: item.image_id,
        duration_ms: item.duration_ms,
        explicit: item.explicit,
        quality: item.quality.map(|quality| quality.as_str().to_owned()),
        quality_tier: item.quality_tier,
        release_date: item.release_date,
        item_count: item.item_count,
        track_number: item.track_number,
        volume_number: item.volume_number,
        artist_id: item.artist_id,
        album_id: item.album_id,
        description: item.description,
        video_cover_id: item.video_cover_id,
        saved: item.saved,
    }
}

fn library_stats_from(value: &Value) -> LibraryStats {
    LibraryStats {
        tracks: value.get("tracks").and_then(Value::as_u64).unwrap_or(0),
        albums: value.get("albums").and_then(Value::as_u64).unwrap_or(0),
        artists: value.get("artists").and_then(Value::as_u64).unwrap_or(0),
        playlists: value.get("playlists").and_then(Value::as_u64).unwrap_or(0),
        downloads: value.get("downloads").and_then(Value::as_u64).unwrap_or(0),
        history: value.get("history").and_then(Value::as_u64).unwrap_or(0),
    }
}

pub fn library_stats_of(stats: &Value) -> LibraryStats {
    library_stats_from(stats)
}

pub fn library_sync_of(sync: &Value) -> LibrarySync {
    let stats = library_stats_from(sync);
    LibrarySync {
        tracks: stats.tracks,
        albums: stats.albums,
        artists: stats.artists,
        playlists: stats.playlists,
    }
}

fn library_item_from_detail(item: CatalogDetailItem) -> LibraryItem {
    LibraryItem {
        item_type: item.item_type,
        id: item.id,
        title: item.title,
        subtitle: item.subtitle,
        image_id: item.image_id,
        duration_ms: item.duration_ms,
        explicit: item.explicit,
        quality: item.quality,
        quality_tier: item.quality_tier,
        release_date: item.release_date,
        item_count: item.item_count,
        track_number: item.track_number,
        volume_number: item.volume_number,
        artist_id: item.artist_id,
        album_id: item.album_id,
        description: None,
        video_cover_id: item.video_cover_id,
        saved: Some(true),
    }
}

fn library_item_from_track(track: TrackSummary) -> LibraryItem {
    LibraryItem {
        item_type: String::from("track"),
        id: track.track_id,
        title: track.title,
        subtitle: Some(track.artist_name),
        image_id: track.image_id,
        duration_ms: Some(track.duration_ms),
        explicit: track.explicit,
        quality: track.quality,
        quality_tier: track.quality_tier,
        release_date: None,
        item_count: None,
        track_number: None,
        volume_number: None,
        artist_id: track.artist_id,
        album_id: track.album_id,
        description: None,
        video_cover_id: None,
        saved: Some(true),
    }
}

pub fn fake_library_page(kind: &str, limit: u32, offset: u32) -> LibraryPage {
    let results = fake_catalog_search("", None, None);
    let all: Vec<LibraryItem> = match kind {
        "albums" => results
            .albums
            .into_iter()
            .map(library_item_from_detail)
            .collect(),
        "artists" => results
            .artists
            .into_iter()
            .map(library_item_from_detail)
            .collect(),
        "playlists" => results
            .playlists
            .into_iter()
            .map(library_item_from_detail)
            .collect(),
        "tracks" | "favorites" => results
            .tracks
            .into_iter()
            .map(library_item_from_track)
            .collect(),
        _ => Vec::new(),
    };
    let total = all.len() as u64;
    let inicio = (offset as usize).min(all.len());
    let fim = (inicio + (limit.max(1) as usize)).min(all.len());
    LibraryPage {
        items: all[inicio..fim].to_vec(),
        total,
    }
}

pub fn fake_downloads_page() -> LibraryPage {
    let results = fake_catalog_search("", None, None);
    let items: Vec<LibraryItem> = results
        .tracks
        .into_iter()
        .take(2)
        .enumerate()
        .map(|(indice, track)| {
            let mut item = library_item_from_track(track);
            item.id = format!("{}", 9001 + indice as u64);
            item
        })
        .collect();
    let total = items.len() as u64;
    LibraryPage { items, total }
}

pub fn fake_library_stats() -> LibraryStats {
    let results = fake_catalog_search("", None, None);
    LibraryStats {
        tracks: results.total_tracks,
        albums: results.total_albums,
        artists: results.total_artists,
        playlists: results.total_playlists,
        downloads: 0,
        history: 0,
    }
}

pub fn fake_library_sync() -> LibrarySync {
    let stats = fake_library_stats();
    LibrarySync {
        tracks: stats.tracks,
        albums: stats.albums,
        artists: stats.artists,
        playlists: stats.playlists,
    }
}

pub fn catalog_suggest_params(query: String, limit: Option<u32>) -> Result<Value, EngineError> {
    let query = query.trim();
    if query.is_empty() {
        return Err(EngineError::new(
            "invalid_request",
            "query é obrigatória",
            false,
        ));
    }
    let limit = limit.unwrap_or(search_limits::DEFAULT);
    if !(search_limits::MIN..=search_limits::MAX).contains(&limit) {
        return Err(EngineError::new(
            "catalog_limit",
            format!(
                "limite fora da faixa {}..{}",
                search_limits::MIN,
                search_limits::MAX
            ),
            false,
        ));
    }
    Ok(json!({ "query": query, "limit": limit }))
}

pub fn catalog_suggest_of(value: &Value) -> Vec<CatalogSuggestion> {
    let itens = value
        .as_array()
        .map(|entries| entries.as_slice())
        .or_else(|| {
            value
                .get("items")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
        })
        .unwrap_or_default();
    itens.iter().filter_map(suggest_item).collect()
}

fn suggest_item(entry: &Value) -> Option<CatalogSuggestion> {
    let kind = entry
        .get("kind")
        .and_then(Value::as_str)
        .map(|kind| kind.to_ascii_lowercase())
        .filter(|kind| !kind.is_empty())?;
    let id = text_field(entry, "id").filter(|id| !id.is_empty())?;
    let title = text_field(entry, "title").filter(|title| !title.is_empty())?;
    Some(CatalogSuggestion {
        kind,
        id,
        title,
        subtitle: text_field(entry, "subtitle").unwrap_or_default(),
    })
}

pub fn fake_catalog_suggest(query: &str, limit: u32) -> Vec<CatalogSuggestion> {
    let needle = query.trim().to_lowercase();
    let todas = [
        ("artist", "fake-art-01", "Íris Cobalto", "Artista"),
        ("album", "fake-alb-01", "Maré de Vidro", "Íris Cobalto"),
        ("album", "fake-alb-03", "Poeira Fina", "Íris Cobalto"),
        (
            "track",
            "fake-trk-01",
            "Fio de Luz",
            "Íris Cobalto — Maré de Vidro",
        ),
        (
            "track",
            "fake-trk-02",
            "Maré de Vidro",
            "Íris Cobalto — Maré de Vidro",
        ),
        (
            "track",
            "fake-trk-05",
            "Horizonte",
            "Íris Cobalto — Poeira Fina",
        ),
        ("playlist", "fake-pl-01", "Maré alta", "Íris Cobalto"),
    ];
    todas
        .iter()
        .filter(|(_, _, title, subtitle)| {
            needle.is_empty()
                || format!("{title} {subtitle}")
                    .to_lowercase()
                    .contains(&needle)
        })
        .take(limit.max(1) as usize)
        .map(|(kind, id, title, subtitle)| CatalogSuggestion {
            kind: String::from(*kind),
            id: String::from(*id),
            title: String::from(*title),
            subtitle: String::from(*subtitle),
        })
        .collect()
}

pub fn downloads_remove_params(track_id: i64) -> Result<Value, EngineError> {
    if track_id <= 0 {
        return Err(EngineError::new(
            "invalid_request",
            "track_id é obrigatório",
            false,
        ));
    }
    Ok(json!({ "track_id": track_id }))
}

pub fn downloads_remove_of(value: &Value) -> Result<DownloadsRemoveResult, EngineError> {
    let result: payloads::DownloadRemoveResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("downloads.remove fora do contrato"))?;
    Ok(DownloadsRemoveResult {
        track_id: result.track_id,
        removed: result.removed,
    })
}

pub fn somar_cache(diretorio: &std::path::Path) -> CacheTamanho {
    let mut bytes = 0u64;
    let mut arquivos = 0u64;
    let mut pilha = vec![diretorio.to_path_buf()];
    while let Some(atual) = pilha.pop() {
        let Ok(entradas) = std::fs::read_dir(&atual) else {
            continue;
        };
        for entrada in entradas.flatten() {
            let caminho = entrada.path();
            let Ok(meta) = std::fs::symlink_metadata(&caminho) else {
                continue;
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                pilha.push(caminho);
            } else if meta.is_file() {
                bytes = bytes.saturating_add(meta.len());
                arquivos = arquivos.saturating_add(1);
            }
        }
    }
    CacheTamanho { bytes, arquivos }
}

pub fn catalog_home_params(
    feed: Option<String>,
    limit: Option<u32>,
    country: Option<String>,
    locale: Option<String>,
) -> Result<Value, EngineError> {
    let mut params = serde_json::Map::new();

    if let Some(feed) = texto_presente(feed) {
        params.insert(String::from("feed"), Value::String(feed));
    }

    if let Some(limit) = limit {
        if !(CATALOG_HOME_LIMIT_MIN..=CATALOG_HOME_LIMIT_MAX).contains(&limit) {
            return Err(EngineError::new(
                "catalog_limit",
                format!("limite fora da faixa {CATALOG_HOME_LIMIT_MIN}..{CATALOG_HOME_LIMIT_MAX}"),
                false,
            ));
        }
        params.insert(String::from("limit"), json!(limit));
    }

    if let Some(country) = texto_presente(country) {
        params.insert(String::from("country"), Value::String(country));
    }

    if let Some(locale) = texto_presente(locale) {
        params.insert(String::from("locale"), Value::String(locale));
    }

    Ok(Value::Object(params))
}

pub fn catalog_home_of(page: &Value) -> Result<CatalogHomePage, EngineError> {
    catalog_page_of(page, "catalog.home")
}

pub fn catalog_explore_of(page: &Value) -> Result<CatalogHomePage, EngineError> {
    catalog_page_of(page, "catalog.explore")
}

fn catalog_page_of(page: &Value, metodo: &str) -> Result<CatalogHomePage, EngineError> {
    let page: payloads::CatalogPage = serde_json::from_value(page.clone())
        .map_err(|_| EngineError::protocol(format!("{metodo} fora do contrato")))?;

    Ok(CatalogHomePage {
        sections: page
            .sections
            .into_iter()
            .map(catalog_home_section)
            .collect(),
        audience: page.audience,
        country: page.country,
        locale: page.locale,
        images: page.images.map(catalog_home_images),
    })
}

pub fn catalog_explore_params(
    limit: Option<u32>,
    country: Option<String>,
    locale: Option<String>,
) -> Result<Value, EngineError> {
    catalog_home_params(None, limit, country, locale)
}

pub fn catalog_detail_params(id: String) -> Result<Value, EngineError> {
    let id = id.trim();
    if id.is_empty() {
        return Err(EngineError::new(
            "catalog_invalid_id",
            "id é obrigatório",
            false,
        ));
    }
    Ok(json!({ "id": id }))
}

pub fn catalog_artist_params(id: String, limit: Option<u32>) -> Result<Value, EngineError> {
    let id = id.trim();
    if id.is_empty() {
        return Err(EngineError::new(
            "catalog_invalid_id",
            "id é obrigatório",
            false,
        ));
    }
    let mut params = serde_json::Map::new();
    params.insert(String::from("id"), Value::String(id.to_owned()));
    if let Some(limit) = limit {
        if !(CATALOG_HOME_LIMIT_MIN..=CATALOG_HOME_LIMIT_MAX).contains(&limit) {
            return Err(EngineError::new(
                "catalog_limit",
                format!("limite fora da faixa {CATALOG_HOME_LIMIT_MIN}..{CATALOG_HOME_LIMIT_MAX}"),
                false,
            ));
        }
        params.insert(String::from("limit"), json!(limit));
    }
    Ok(Value::Object(params))
}

pub fn catalog_more_params(cursor: String, limit: Option<u32>) -> Result<Value, EngineError> {
    let cursor = cursor.trim();
    if cursor.is_empty() {
        return Err(EngineError::new(
            "catalog_invalid_cursor",
            "cursor é obrigatório",
            false,
        ));
    }
    let mut params = serde_json::Map::new();
    params.insert(String::from("cursor"), Value::String(cursor.to_owned()));
    if let Some(limit) = limit {
        if !(CATALOG_HOME_LIMIT_MIN..=CATALOG_HOME_LIMIT_MAX).contains(&limit) {
            return Err(EngineError::new(
                "catalog_limit",
                format!("limite fora da faixa {CATALOG_HOME_LIMIT_MIN}..{CATALOG_HOME_LIMIT_MAX}"),
                false,
            ));
        }
        params.insert(String::from("limit"), json!(limit));
    }
    Ok(Value::Object(params))
}

pub fn collection_mixes_params(
    limit: Option<u32>,
    cursor: Option<String>,
) -> Result<Value, EngineError> {
    let mut params = serde_json::Map::new();
    if let Some(limit) = limit {
        if !(CATALOG_HOME_LIMIT_MIN..=CATALOG_HOME_LIMIT_MAX).contains(&limit) {
            return Err(EngineError::new(
                "catalog_limit",
                format!("limite fora da faixa {CATALOG_HOME_LIMIT_MIN}..{CATALOG_HOME_LIMIT_MAX}"),
                false,
            ));
        }
        params.insert(String::from("limit"), json!(limit));
    }
    if let Some(cursor) = cursor {
        let cursor = cursor.trim();
        if cursor.is_empty() || cursor.len() > talune_protocol::catalog_limits::MAX_CURSOR_LEN {
            return Err(EngineError::new(
                "catalog_invalid_cursor",
                "cursor inválido",
                false,
            ));
        }
        params.insert(String::from("cursor"), Value::String(cursor.to_owned()));
    }
    Ok(Value::Object(params))
}

pub fn collection_feed_params(limit: Option<u32>) -> Result<Value, EngineError> {
    let mut params = serde_json::Map::new();
    if let Some(limit) = limit {
        if !(CATALOG_HOME_LIMIT_MIN..=CATALOG_HOME_LIMIT_MAX).contains(&limit) {
            return Err(EngineError::new(
                "catalog_limit",
                format!("limite fora da faixa {CATALOG_HOME_LIMIT_MIN}..{CATALOG_HOME_LIMIT_MAX}"),
                false,
            ));
        }
        params.insert(String::from("limit"), json!(limit));
    }
    Ok(Value::Object(params))
}

pub fn collection_feed_of(page: &Value) -> Result<CollectionFeedPage, EngineError> {
    let feed: payloads::CollectionFeedResult = serde_json::from_value(page.clone())
        .map_err(|_| EngineError::protocol("collection.feed fora do contrato"))?;
    Ok(CollectionFeedPage {
        entries: feed
            .entries
            .into_iter()
            .map(|entry| CollectionFeedEntry {
                occurred_at: entry.occurred_at,
                seen: entry.seen,
                item: catalog_detail_item(entry.item),
            })
            .collect(),
        unseen_total: feed.unseen_total,
        images: feed.images.map(catalog_home_images),
    })
}

pub fn conta_of(value: &Value) -> Result<ContaInfo, EngineError> {
    let conta: payloads::AccountResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("account.me fora do contrato"))?;
    Ok(ContaInfo {
        user_id: conta.user_id,
        display_name: conta.display_name,
        email: conta.email,
        country: conta.country,
        subscription_tier: conta.subscription.as_ref().map(|sub| sub.tier.clone()),
        subscription_status: value["subscription"]["status"].as_str().map(str::to_string),
        valid_until: value["subscription"]["valid_until"]
            .as_str()
            .map(str::to_string),
        highest_quality: value["subscription"]["highest_quality"]
            .as_str()
            .map(str::to_string),
    })
}

pub fn letra_of(value: &Value) -> Result<LetraPagina, EngineError> {
    let lines = value["lines"]
        .as_array()
        .map(|lines| {
            lines
                .iter()
                .map(|line| LetraLinha {
                    at_ms: line["at_ms"].as_u64().map(|ms| ms as u32),
                    text: line["text"].as_str().unwrap_or_default().to_string(),
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(LetraPagina {
        track_id: value["track_id"].as_i64().unwrap_or_default(),
        text: value["text"].as_str().unwrap_or_default().to_string(),
        lines,
        synced: value["synced"].as_bool().unwrap_or(false),
        instrumental: value["instrumental"].as_bool().unwrap_or(false),
        provider: value["provider"].as_str().map(str::to_string),
        rtl: value["rtl"].as_bool().unwrap_or(false),
    })
}

pub fn playlist_resultado_of(value: &Value) -> Result<PlaylistResultado, EngineError> {
    let resultado: payloads::PlaylistEditResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("playlist fora do contrato"))?;
    Ok(PlaylistResultado {
        playlist_id: resultado.playlist_id,
        etag: resultado.etag,
    })
}

pub fn uploads_of(value: &Value) -> Result<UploadsPagina, EngineError> {
    let pagina: payloads::UploadsListResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("uploads fora do contrato"))?;
    Ok(UploadsPagina {
        items: pagina
            .items
            .into_iter()
            .map(|item| UploadLancamento {
                id: item.id,
                title: item.title,
                artist_name: item.artist_name,
                public: item.public,
                tracks: item.tracks,
            })
            .collect(),
        next: pagina.next,
    })
}

pub fn atividade_meses_of(value: &Value) -> Result<Vec<AtividadeMes>, EngineError> {
    let resultado: payloads::ActivityTimelineResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("activity fora do contrato"))?;
    Ok(resultado
        .entries
        .into_iter()
        .map(|entry| AtividadeMes {
            month: entry.month,
            kind: entry.kind,
        })
        .collect())
}

pub fn atividade_artistas_of(value: &Value) -> Result<AtividadeArtistas, EngineError> {
    let resultado: payloads::ActivityTopArtistsResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("activity top fora do contrato"))?;
    Ok(AtividadeArtistas {
        artists: resultado
            .artists
            .into_iter()
            .map(catalog_detail_item)
            .collect(),
        period: resultado.period,
    })
}

pub fn fake_playlist_resultado() -> PlaylistResultado {
    PlaylistResultado {
        playlist_id: "fake-playlist".to_string(),
        etag: "fake-etag".to_string(),
    }
}

pub fn fake_uploads() -> UploadsPagina {
    UploadsPagina {
        items: vec![UploadLancamento {
            id: "fake-release".to_string(),
            title: "Single Fixture".to_string(),
            artist_name: "Artista Fixture".to_string(),
            public: false,
            tracks: 1,
        }],
        next: None,
    }
}

pub fn fake_atividade_meses() -> Vec<AtividadeMes> {
    vec![AtividadeMes {
        month: "2026-10".to_string(),
        kind: "month".to_string(),
    }]
}

pub fn fake_atividade_artistas(period: String) -> AtividadeArtistas {
    AtividadeArtistas {
        artists: Vec::new(),
        period,
    }
}

pub fn fake_conta() -> ContaInfo {
    ContaInfo {
        user_id: 42,
        display_name: Some("Conta Fixture".to_string()),
        email: Some("fixture@talune.audio".to_string()),
        country: "BR".to_string(),
        subscription_tier: Some("HIFI".to_string()),
        subscription_status: Some("ACTIVE".to_string()),
        valid_until: None,
        highest_quality: Some("HI_RES_LOSSLESS".to_string()),
    }
}

pub fn fake_letra(track_id: i64) -> LetraPagina {
    LetraPagina {
        track_id,
        text: "primeira linha\nsegunda linha".to_string(),
        lines: vec![
            LetraLinha {
                at_ms: Some(0),
                text: "primeira linha".to_string(),
            },
            LetraLinha {
                at_ms: Some(5_000),
                text: "segunda linha".to_string(),
            },
        ],
        synced: true,
        instrumental: false,
        provider: Some("FIXTURE".to_string()),
        rtl: false,
    }
}

pub fn collection_mixes_of(page: &Value) -> Result<CatalogDetailPage, EngineError> {
    let page: payloads::CatalogPage = serde_json::from_value(page.clone())
        .map_err(|_| EngineError::protocol("collection.mixes fora do contrato"))?;
    Ok(CatalogDetailPage {
        item: page.item.map(catalog_detail_item),
        sections: page
            .sections
            .into_iter()
            .map(catalog_detail_section)
            .collect(),
        audience: page.audience,
        country: page.country,
        locale: page.locale,
        images: page.images.map(catalog_home_images),
    })
}

pub fn catalog_album_credits_of(value: &Value) -> Result<CatalogAlbumCredits, EngineError> {
    let credits: payloads::AlbumCredits = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("catalog credits fora do contrato"))?;

    Ok(CatalogAlbumCredits {
        review: credits.review.map(|review| CatalogAlbumReview {
            source: review.source,
            text: review.text,
        }),
        roles: credits
            .roles
            .into_iter()
            .map(|role| CatalogCreditRole {
                role: role.role,
                contributors: role
                    .contributors
                    .into_iter()
                    .map(|contributor| CatalogCreditContributor {
                        name: contributor.name,
                        artist_id: contributor.artist_id,
                    })
                    .collect(),
            })
            .collect(),
    })
}

pub fn fake_catalog_album_credits() -> CatalogAlbumCredits {
    CatalogAlbumCredits {
        review: Some(CatalogAlbumReview {
            source: String::from("TiVo"),
            text: String::from(
                "Maré de Vidro é um mergulho fictício em guitarras costeiras, feito para exercitar a resenha sem rede.",
            ),
        }),
        roles: vec![
            CatalogCreditRole {
                role: String::from("Main Artist"),
                contributors: vec![CatalogCreditContributor {
                    name: String::from("Íris Cobalto"),
                    artist_id: Some(String::from("fake-art-01")),
                }],
            },
            CatalogCreditRole {
                role: String::from("Producer"),
                contributors: vec![
                    CatalogCreditContributor {
                        name: String::from("Téo Vento"),
                        artist_id: Some(String::from("fake-art-02")),
                    },
                    CatalogCreditContributor {
                        name: String::from("Marina Sala"),
                        artist_id: None,
                    },
                ],
            },
        ],
    }
}

pub fn cache_limpar_of(value: &Value) -> Result<CacheLimparResultado, EngineError> {
    let result: payloads::CacheClearResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("cache clear fora do contrato"))?;
    Ok(CacheLimparResultado {
        removed: result.removed,
    })
}

pub fn fake_cache_limpar() -> CacheLimparResultado {
    CacheLimparResultado { removed: 0 }
}

pub fn cache_podar_of(value: &Value) -> Result<CachePodarResultado, EngineError> {
    let result: payloads::CachePruneResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("cache prune fora do contrato"))?;
    Ok(CachePodarResultado {
        removed: result.removed,
        freed_bytes: result.freed_bytes,
    })
}

pub fn fake_cache_podar() -> CachePodarResultado {
    CachePodarResultado {
        removed: 0,
        freed_bytes: 0,
    }
}

pub fn catalog_album_review_of(
    value: &Value,
) -> Result<Option<CatalogAlbumReview>, EngineError> {
    let review: Option<payloads::AlbumReview> = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("catalog review fora do contrato"))?;
    Ok(review.map(|review| CatalogAlbumReview {
        source: review.source,
        text: review.text,
    }))
}

pub fn fake_catalog_album_review() -> Option<CatalogAlbumReview> {
    Some(CatalogAlbumReview {
        source: String::from("TiVo"),
        text: String::from(
            "Maré de Vidro é um mergulho fictício em guitarras costeiras, feito para exercitar a resenha sem rede.",
        ),
    })
}

pub fn catalog_artist_bio_of(value: &Value) -> Result<Option<CatalogArtistBio>, EngineError> {
    let bio: Option<payloads::ArtistBio> = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("catalog bio fora do contrato"))?;
    Ok(bio.map(|bio| CatalogArtistBio {
        source: bio.source,
        text: bio.text,
    }))
}

pub fn fake_catalog_artist_bio() -> Option<CatalogArtistBio> {
    Some(CatalogArtistBio {
        source: String::from("TiVo"),
        text: String::from(
            "Íris Cobalto é uma voz fictícia do litoral, feita para exercitar a bio sem rede.",
        ),
    })
}

pub fn video_get_of(value: &Value) -> Result<VideoResultado, EngineError> {
    let video: payloads::VideoGetResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("video get fora do contrato"))?;
    Ok(VideoResultado {
        mime: video.mime,
        data_base64: video.data_base64,
    })
}

pub fn fake_video_get() -> VideoResultado {
    VideoResultado {
        mime: String::from("video/mp4"),
        data_base64: String::new(),
    }
}

pub fn catalog_detail_of(page: &Value) -> Result<CatalogDetailPage, EngineError> {
    let page: payloads::CatalogPage = serde_json::from_value(page.clone())
        .map_err(|_| EngineError::protocol("catalog detail fora do contrato"))?;

    Ok(CatalogDetailPage {
        item: page.item.map(catalog_detail_item),
        sections: page
            .sections
            .into_iter()
            .map(catalog_detail_section)
            .collect(),
        audience: page.audience,
        country: page.country,
        locale: page.locale,
        images: page.images.map(catalog_home_images),
    })
}

fn catalog_detail_section(section: payloads::CatalogSection) -> CatalogDetailSection {
    let requires_session = section.needs_session();

    CatalogDetailSection {
        id: section.id,
        kind: section.kind,
        title: section.title,
        subtitle: section.subtitle,
        layout: section.layout,
        items: section.items.into_iter().map(catalog_detail_item).collect(),
        next_cursor: section.next_cursor,
        total: section.total,
        requires_session,
    }
}

fn catalog_detail_item(item: payloads::CatalogItem) -> CatalogDetailItem {
    CatalogDetailItem {
        video_cover_id: item.video_cover_id,
        item_type: item.item_type,
        id: item.id,
        title: item.title,
        subtitle: item.subtitle,
        image_id: item.image_id,
        quality: item.quality.map(|quality| quality.as_str().to_owned()),
        quality_tier: item.quality_tier,
        duration_ms: item.duration_ms,
        track_number: item.track_number,
        volume_number: item.volume_number,
        release_date: item.release_date,
        item_count: item.item_count,
        explicit: item.explicit,
        available: item.available,
        artist_id: item.artist_id,
        album_id: item.album_id,
        description: item.description,
    }
}

pub fn fake_catalog_album(id: &str) -> Result<CatalogDetailPage, EngineError> {
    if id.starts_with("art") || id.contains("art-") {
        return Err(EngineError::new("not_found", "álbum não encontrado", false));
    }
    let fake_id = if id.is_empty() { "fake-alb-01" } else { id };
    let item = CatalogDetailItem {
        video_cover_id: None,
        item_type: String::from("album"),
        id: fake_id.to_owned(),
        title: String::from("Maré de Vidro"),
        subtitle: Some(String::from("Íris Cobalto")),
        image_id: Some(String::from("alb/fake-01")),
        quality: Some(String::from("HI_RES_LOSSLESS")),
        quality_tier: None,
        duration_ms: Some(1243000),
        track_number: None,
        volume_number: None,
        release_date: Some(String::from("2026-03-15")),
        item_count: Some(5),
        explicit: Some(false),
        available: Some(true),
        artist_id: Some(String::from("fake-art-01")),
        album_id: None,
        description: None,
    };

    let faixas = vec![
        CatalogDetailItem {
            video_cover_id: None,
            item_type: String::from("track"),
            id: String::from("fake-trk-01"),
            title: String::from("Fio de Luz"),
            subtitle: Some(String::from("Íris Cobalto")),
            image_id: Some(String::from("alb/fake-01")),
            quality: Some(String::from("LOSSLESS")),
            quality_tier: None,
            duration_ms: Some(252000),
            track_number: Some(1),
            volume_number: Some(1),
            release_date: None,
            item_count: None,
            explicit: Some(false),
            available: Some(true),
            artist_id: Some(String::from("fake-art-01")),
            album_id: Some(fake_id.to_owned()),
            description: None,
        },
        CatalogDetailItem {
            video_cover_id: None,
            item_type: String::from("track"),
            id: String::from("fake-trk-02"),
            title: String::from("Maré de Vidro"),
            subtitle: Some(String::from("Íris Cobalto")),
            image_id: Some(String::from("alb/fake-01")),
            quality: Some(String::from("LOSSLESS")),
            quality_tier: None,
            duration_ms: Some(303000),
            track_number: Some(2),
            volume_number: Some(1),
            release_date: None,
            item_count: None,
            explicit: Some(false),
            available: Some(true),
            artist_id: Some(String::from("fake-art-01")),
            album_id: Some(fake_id.to_owned()),
            description: None,
        },
        CatalogDetailItem {
            video_cover_id: None,
            item_type: String::from("track"),
            id: String::from("fake-trk-03"),
            title: String::from("Cobalto"),
            subtitle: Some(String::from("Íris Cobalto")),
            image_id: Some(String::from("alb/fake-01")),
            quality: Some(String::from("LOSSLESS")),
            quality_tier: None,
            duration_ms: Some(228000),
            track_number: Some(3),
            volume_number: Some(1),
            release_date: None,
            item_count: None,
            explicit: Some(false),
            available: Some(true),
            artist_id: Some(String::from("fake-art-01")),
            album_id: Some(fake_id.to_owned()),
            description: None,
        },
        CatalogDetailItem {
            video_cover_id: None,
            item_type: String::from("track"),
            id: String::from("fake-trk-04"),
            title: String::from("Neblina"),
            subtitle: Some(String::from("Íris Cobalto")),
            image_id: Some(String::from("alb/fake-01")),
            quality: Some(String::from("LOSSLESS")),
            quality_tier: None,
            duration_ms: Some(266000),
            track_number: Some(4),
            volume_number: Some(1),
            release_date: None,
            item_count: None,
            explicit: Some(false),
            available: Some(true),
            artist_id: Some(String::from("fake-art-01")),
            album_id: Some(fake_id.to_owned()),
            description: None,
        },
        CatalogDetailItem {
            video_cover_id: None,
            item_type: String::from("track"),
            id: String::from("fake-trk-05"),
            title: String::from("Horizonte"),
            subtitle: Some(String::from("Íris Cobalto")),
            image_id: Some(String::from("alb/fake-01")),
            quality: Some(String::from("HI_RES")),
            quality_tier: None,
            duration_ms: Some(194000),
            track_number: Some(5),
            volume_number: Some(1),
            release_date: None,
            item_count: None,
            explicit: Some(false),
            available: Some(true),
            artist_id: Some(String::from("fake-art-01")),
            album_id: Some(fake_id.to_owned()),
            description: None,
        },
    ];

    let section_tracks = CatalogDetailSection {
        id: String::from("tracks"),
        kind: String::from("tracks"),
        title: String::from("Faixas"),
        subtitle: None,
        layout: Some(String::from("list")),
        items: faixas,
        next_cursor: None,
        total: None,
        requires_session: false,
    };

    let more_albums = CatalogDetailSection {
        id: String::from("more_albums"),
        kind: String::from("albums"),
        title: String::from("Mais álbuns de Íris Cobalto"),
        subtitle: None,
        layout: Some(String::from("grid")),
        items: vec![
            CatalogDetailItem {
                video_cover_id: None,
                item_type: String::from("album"),
                id: String::from("fake-alb-02"),
                title: String::from("Cidade Submersa"),
                subtitle: Some(String::from("2025 · Álbum")),
                image_id: Some(String::from("alb/fake-02")),
                quality: Some(String::from("LOSSLESS")),
                quality_tier: None,
                duration_ms: None,
                track_number: None,
                volume_number: None,
                release_date: Some(String::from("2025-06-20")),
                item_count: Some(8),
                explicit: Some(false),
                available: Some(true),
                artist_id: Some(String::from("fake-art-01")),
                album_id: None,
                description: None,
            },
            CatalogDetailItem {
                video_cover_id: None,
                item_type: String::from("album"),
                id: String::from("fake-alb-03"),
                title: String::from("Poeira Fina"),
                subtitle: Some(String::from("2024 · Álbum")),
                image_id: Some(String::from("alb/fake-03")),
                quality: Some(String::from("HI_RES")),
                quality_tier: None,
                duration_ms: None,
                track_number: None,
                volume_number: None,
                release_date: Some(String::from("2024-11-10")),
                item_count: Some(10),
                explicit: Some(false),
                available: Some(true),
                artist_id: Some(String::from("fake-art-01")),
                album_id: None,
                description: None,
            },
        ],
        next_cursor: None,
        total: None,
        requires_session: false,
    };

    let similar_artists = CatalogDetailSection {
        id: String::from("similar_artists"),
        kind: String::from("artists"),
        title: String::from("Artistas semelhantes"),
        subtitle: None,
        layout: Some(String::from("grid")),
        items: vec![
            CatalogDetailItem {
                video_cover_id: None,
                item_type: String::from("artist"),
                id: String::from("fake-art-02"),
                title: String::from("Téo Vento"),
                subtitle: Some(String::from("Artista")),
                image_id: Some(String::from("art/fake-02")),
                quality: None,
                quality_tier: None,
                duration_ms: None,
                track_number: None,
                volume_number: None,
                release_date: None,
                item_count: Some(54000),
                explicit: Some(false),
                available: Some(true),
                artist_id: None,
                album_id: None,
                description: None,
            },
            CatalogDetailItem {
                video_cover_id: None,
                item_type: String::from("artist"),
                id: String::from("fake-art-03"),
                title: String::from("Clara Noroeste"),
                subtitle: Some(String::from("Artista")),
                image_id: Some(String::from("art/fake-03")),
                quality: None,
                quality_tier: None,
                duration_ms: None,
                track_number: None,
                volume_number: None,
                release_date: None,
                item_count: Some(89000),
                explicit: Some(false),
                available: Some(true),
                artist_id: None,
                album_id: None,
                description: None,
            },
        ],
        next_cursor: None,
        total: None,
        requires_session: false,
    };

    Ok(CatalogDetailPage {
        item: Some(item),
        sections: vec![section_tracks, more_albums, similar_artists],
        audience: Some(String::from("guest")),
        country: None,
        locale: None,
        images: Some(CatalogImageTemplate {
            url: String::from("https://images.example/images/{id}/{size}x{size}.jpg"),
            sizes: vec![80, 160, 320, 640, 1280],
        }),
    })
}

pub fn fake_catalog_artist(id: &str) -> Result<CatalogDetailPage, EngineError> {
    let fake_id = if id.is_empty() { "fake-art-01" } else { id };
    let item = CatalogDetailItem {
        video_cover_id: None,
        item_type: String::from("artist"),
        id: fake_id.to_owned(),
        title: String::from("Íris Cobalto"),
        subtitle: None,
        image_id: Some(String::from("art/fake-01")),
        quality: None,
        quality_tier: None,
        duration_ms: None,
        track_number: None,
        volume_number: None,
        release_date: None,
        item_count: None,
        explicit: None,
        available: Some(true),
        artist_id: None,
        album_id: None,
        description: Some(String::from(
            "Íris Cobalto é um projeto fictício de dream pop costeiro, feito para exercitar a bio do artista sem rede.",
        )),
    };

    let top_tracks = CatalogDetailSection {
        id: String::from("top_tracks"),
        kind: String::from("top_tracks"),
        title: String::from("Músicas mais populares"),
        subtitle: None,
        layout: Some(String::from("list")),
        items: vec![
            CatalogDetailItem {
                video_cover_id: None,
                item_type: String::from("track"),
                id: String::from("fake-trk-01"),
                title: String::from("Fio de Luz"),
                subtitle: Some(String::from("Íris Cobalto")),
                image_id: Some(String::from("alb/fake-01")),
                quality: Some(String::from("LOSSLESS")),
                quality_tier: None,
                duration_ms: Some(252000),
                track_number: Some(1),
                volume_number: Some(1),
                release_date: None,
                item_count: None,
                explicit: Some(false),
                available: Some(true),
                artist_id: Some(fake_id.to_owned()),
                album_id: Some(String::from("fake-alb-01")),
                description: None,
            },
            CatalogDetailItem {
                video_cover_id: None,
                item_type: String::from("track"),
                id: String::from("fake-trk-02"),
                title: String::from("Maré de Vidro"),
                subtitle: Some(String::from("Íris Cobalto")),
                image_id: Some(String::from("alb/fake-01")),
                quality: Some(String::from("LOSSLESS")),
                quality_tier: None,
                duration_ms: Some(303000),
                track_number: Some(2),
                volume_number: Some(1),
                release_date: None,
                item_count: None,
                explicit: Some(false),
                available: Some(true),
                artist_id: Some(fake_id.to_owned()),
                album_id: Some(String::from("fake-alb-01")),
                description: None,
            },
            CatalogDetailItem {
                video_cover_id: None,
                item_type: String::from("track"),
                id: String::from("fake-trk-03"),
                title: String::from("Cobalto"),
                subtitle: Some(String::from("Íris Cobalto")),
                image_id: Some(String::from("alb/fake-01")),
                quality: Some(String::from("LOSSLESS")),
                quality_tier: None,
                duration_ms: Some(228000),
                track_number: Some(3),
                volume_number: Some(1),
                release_date: None,
                item_count: None,
                explicit: Some(false),
                available: Some(true),
                artist_id: Some(fake_id.to_owned()),
                album_id: Some(String::from("fake-alb-01")),
                description: None,
            },
            CatalogDetailItem {
                video_cover_id: None,
                item_type: String::from("track"),
                id: String::from("fake-trk-04"),
                title: String::from("Neblina"),
                subtitle: Some(String::from("Íris Cobalto")),
                image_id: Some(String::from("alb/fake-02")),
                quality: Some(String::from("LOSSLESS")),
                quality_tier: None,
                duration_ms: Some(266000),
                track_number: Some(4),
                volume_number: Some(1),
                release_date: None,
                item_count: None,
                explicit: Some(false),
                available: Some(true),
                artist_id: Some(fake_id.to_owned()),
                album_id: Some(String::from("fake-alb-02")),
                description: None,
            },
            CatalogDetailItem {
                video_cover_id: None,
                item_type: String::from("track"),
                id: String::from("fake-trk-05"),
                title: String::from("Horizonte"),
                subtitle: Some(String::from("Íris Cobalto")),
                image_id: Some(String::from("alb/fake-03")),
                quality: Some(String::from("HI_RES")),
                quality_tier: None,
                duration_ms: Some(194000),
                track_number: Some(5),
                volume_number: Some(1),
                release_date: None,
                item_count: None,
                explicit: Some(false),
                available: Some(true),
                artist_id: Some(fake_id.to_owned()),
                album_id: Some(String::from("fake-alb-03")),
                description: None,
            },
        ],
        next_cursor: None,
        total: None,
        requires_session: false,
    };

    let albums = CatalogDetailSection {
        id: String::from("albums"),
        kind: String::from("albums"),
        title: String::from("Álbuns"),
        subtitle: None,
        layout: Some(String::from("grid")),
        items: vec![
            CatalogDetailItem {
                video_cover_id: None,
                item_type: String::from("album"),
                id: String::from("fake-alb-01"),
                title: String::from("Maré de Vidro"),
                subtitle: Some(String::from("2026 · Álbum")),
                image_id: Some(String::from("alb/fake-01")),
                quality: Some(String::from("LOSSLESS")),
                quality_tier: None,
                duration_ms: None,
                track_number: None,
                volume_number: None,
                release_date: Some(String::from("2026-03-15")),
                item_count: Some(5),
                explicit: Some(false),
                available: Some(true),
                artist_id: Some(fake_id.to_owned()),
                album_id: None,
                description: None,
            },
            CatalogDetailItem {
                video_cover_id: None,
                item_type: String::from("album"),
                id: String::from("fake-alb-02"),
                title: String::from("Cidade Submersa"),
                subtitle: Some(String::from("2025 · Álbum")),
                image_id: Some(String::from("alb/fake-02")),
                quality: Some(String::from("LOSSLESS")),
                quality_tier: None,
                duration_ms: None,
                track_number: None,
                volume_number: None,
                release_date: Some(String::from("2025-06-20")),
                item_count: Some(8),
                explicit: Some(false),
                available: Some(true),
                artist_id: Some(fake_id.to_owned()),
                album_id: None,
                description: None,
            },
            CatalogDetailItem {
                video_cover_id: None,
                item_type: String::from("album"),
                id: String::from("fake-alb-03"),
                title: String::from("Poeira Fina"),
                subtitle: Some(String::from("2024 · Álbum")),
                image_id: Some(String::from("alb/fake-03")),
                quality: Some(String::from("HI_RES")),
                quality_tier: None,
                duration_ms: None,
                track_number: None,
                volume_number: None,
                release_date: Some(String::from("2024-11-10")),
                item_count: Some(10),
                explicit: Some(false),
                available: Some(true),
                artist_id: Some(fake_id.to_owned()),
                album_id: None,
                description: None,
            },
        ],
        next_cursor: None,
        total: None,
        requires_session: false,
    };

    let singles = CatalogDetailSection {
        id: String::from("singles"),
        kind: String::from("singles"),
        title: String::from("EPs e Singles"),
        subtitle: None,
        layout: Some(String::from("grid")),
        items: vec![
            CatalogDetailItem {
                video_cover_id: None,
                item_type: String::from("album"),
                id: String::from("fake-ep-01"),
                title: String::from("Vento Solar"),
                subtitle: Some(String::from("2026 · Single")),
                image_id: Some(String::from("alb/fake-01")),
                quality: Some(String::from("LOSSLESS")),
                quality_tier: None,
                duration_ms: None,
                track_number: None,
                volume_number: None,
                release_date: Some(String::from("2026-01-10")),
                item_count: Some(2),
                explicit: Some(false),
                available: Some(true),
                artist_id: Some(fake_id.to_owned()),
                album_id: None,
                description: None,
            },
            CatalogDetailItem {
                video_cover_id: None,
                item_type: String::from("album"),
                id: String::from("fake-ep-02"),
                title: String::from("Quadrante"),
                subtitle: Some(String::from("2025 · EP")),
                image_id: Some(String::from("alb/fake-02")),
                quality: Some(String::from("HI_RES")),
                quality_tier: None,
                duration_ms: None,
                track_number: None,
                volume_number: None,
                release_date: Some(String::from("2025-08-04")),
                item_count: Some(4),
                explicit: Some(false),
                available: Some(true),
                artist_id: Some(fake_id.to_owned()),
                album_id: None,
                description: None,
            },
        ],
        next_cursor: None,
        total: None,
        requires_session: false,
    };

    let compilations = CatalogDetailSection {
        id: String::from("compilations"),
        kind: String::from("compilations"),
        title: String::from("Compilações"),
        subtitle: None,
        layout: Some(String::from("grid")),
        items: vec![CatalogDetailItem {
            video_cover_id: None,
            item_type: String::from("album"),
            id: String::from("fake-comp-01"),
            title: String::from("Essenciais: Íris Cobalto"),
            subtitle: Some(String::from("2025 · Coletânea")),
            image_id: Some(String::from("alb/fake-03")),
            quality: Some(String::from("LOSSLESS")),
            quality_tier: None,
            duration_ms: None,
            track_number: None,
            volume_number: None,
            release_date: Some(String::from("2025-12-01")),
            item_count: Some(15),
            explicit: Some(false),
            available: Some(true),
            artist_id: Some(fake_id.to_owned()),
            album_id: None,
            description: None,
        }],
        next_cursor: None,
        total: None,
        requires_session: false,
    };

    let playlists = CatalogDetailSection {
        id: String::from("playlists"),
        kind: String::from("playlists"),
        title: String::from("Playlists"),
        subtitle: None,
        layout: Some(String::from("grid")),
        items: vec![CatalogDetailItem {
            video_cover_id: None,
            item_type: String::from("playlist"),
            id: String::from("fake-pl-01"),
            title: String::from("Íris Cobalto: Rádio"),
            subtitle: Some(String::from("TIDAL")),
            image_id: Some(String::from("pl/fake-01")),
            quality: None,
            quality_tier: None,
            duration_ms: None,
            track_number: None,
            volume_number: None,
            release_date: None,
            item_count: Some(50),
            explicit: Some(false),
            available: Some(true),
            artist_id: Some(fake_id.to_owned()),
            album_id: None,
            description: None,
        }],
        next_cursor: None,
        total: None,
        requires_session: false,
    };

    let similar_artists = CatalogDetailSection {
        id: String::from("similar_artists"),
        kind: String::from("artists"),
        title: String::from("Artistas semelhantes"),
        subtitle: None,
        layout: Some(String::from("grid")),
        items: vec![
            CatalogDetailItem {
                video_cover_id: None,
                item_type: String::from("artist"),
                id: String::from("fake-art-02"),
                title: String::from("Téo Vento"),
                subtitle: Some(String::from("Artista")),
                image_id: Some(String::from("art/fake-02")),
                quality: None,
                quality_tier: None,
                duration_ms: None,
                track_number: None,
                volume_number: None,
                release_date: None,
                item_count: Some(54000),
                explicit: Some(false),
                available: Some(true),
                artist_id: None,
                album_id: None,
                description: None,
            },
            CatalogDetailItem {
                video_cover_id: None,
                item_type: String::from("artist"),
                id: String::from("fake-art-03"),
                title: String::from("Clara Noroeste"),
                subtitle: Some(String::from("Artista")),
                image_id: Some(String::from("art/fake-03")),
                quality: None,
                quality_tier: None,
                duration_ms: None,
                track_number: None,
                volume_number: None,
                release_date: None,
                item_count: Some(89000),
                explicit: Some(false),
                available: Some(true),
                artist_id: None,
                album_id: None,
                description: None,
            },
        ],
        next_cursor: None,
        total: None,
        requires_session: false,
    };

    Ok(CatalogDetailPage {
        item: Some(item),
        sections: vec![
            top_tracks,
            albums,
            singles,
            compilations,
            playlists,
            similar_artists,
        ],
        audience: Some(String::from("guest")),
        country: None,
        locale: None,
        images: Some(CatalogImageTemplate {
            url: String::from("https://images.example/images/{id}/{size}x{size}.jpg"),
            sizes: vec![80, 160, 320, 640, 1280],
        }),
    })
}

pub fn fake_catalog_more() -> CatalogDetailPage {
    CatalogDetailPage {
        item: None,
        sections: Vec::new(),
        audience: Some(String::from("guest")),
        country: None,
        locale: None,
        images: None,
    }
}

pub fn fake_collection_mixes(cursor: Option<&str>) -> CatalogDetailPage {
    let (id, titulo, proximo): (&str, &str, Option<String>) = match cursor {
        None => ("mix-0001", "Meu Mix 1", Some(String::from("cur-mixes-2"))),
        Some("cur-mixes-2") => ("mix-0002", "Meu Mix 2", None),
        Some(_) => ("mix-0002", "Meu Mix 2", None),
    };
    let item = CatalogDetailItem {
        video_cover_id: None,
        item_type: String::from("playlist"),
        id: id.to_owned(),
        title: titulo.to_owned(),
        subtitle: Some(String::from("Artista Alfa, Artista Beta")),
        image_id: Some(String::from("t:00112233445566778899aabbccddeeff")),
        quality: None,
        quality_tier: None,
        duration_ms: None,
        track_number: None,
        volume_number: None,
        release_date: None,
        item_count: None,
        explicit: Some(false),
        available: Some(true),
        artist_id: None,
        album_id: None,
        description: None,
    };
    let section = CatalogDetailSection {
        id: String::from("mod-my-mixes"),
        kind: String::from("mix_list"),
        title: String::from("Seus mixes"),
        subtitle: None,
        layout: Some(String::from("grid")),
        items: vec![item],
        next_cursor: proximo,
        total: Some(2),
        requires_session: false,
    };
    CatalogDetailPage {
        item: None,
        sections: vec![section],
        audience: Some(String::from("user")),
        country: Some(String::from("BR")),
        locale: Some(String::from("pt-BR")),
        images: Some(CatalogImageTemplate {
            url: String::from("https://images.example/images/{id}/{size}x{size}.jpg"),
            sizes: vec![160, 320, 480, 640, 750, 1080],
        }),
    }
}

pub fn fake_collection_feed() -> CollectionFeedPage {
    let release = CatalogDetailItem {
        video_cover_id: None,
        item_type: String::from("album"),
        id: String::from("2002"),
        title: String::from("Single Um"),
        subtitle: Some(String::from("Artista Alfa")),
        image_id: Some(String::from("alb/2002")),
        quality: None,
        quality_tier: None,
        duration_ms: None,
        track_number: None,
        volume_number: None,
        release_date: Some(String::from("2026-11-01")),
        item_count: Some(1),
        explicit: Some(false),
        available: Some(true),
        artist_id: Some(String::from("1001")),
        album_id: None,
        description: None,
    };
    let mix = CatalogDetailItem {
        video_cover_id: None,
        item_type: String::from("playlist"),
        id: String::from("mix-0001"),
        title: String::from("Meu Mix 1"),
        subtitle: Some(String::from("Artista Alfa, Artista Beta")),
        image_id: Some(String::from("t:00112233445566778899aabbccddeeff")),
        quality: None,
        quality_tier: None,
        duration_ms: None,
        track_number: None,
        volume_number: None,
        release_date: None,
        item_count: None,
        explicit: Some(false),
        available: Some(true),
        artist_id: None,
        album_id: None,
        description: None,
    };
    CollectionFeedPage {
        entries: vec![
            CollectionFeedEntry {
                occurred_at: String::from("2026-11-01"),
                seen: false,
                item: release,
            },
            CollectionFeedEntry {
                occurred_at: String::from("2026-10-01"),
                seen: true,
                item: mix,
            },
        ],
        unseen_total: 1,
        images: Some(CatalogImageTemplate {
            url: String::from("https://images.example/images/{id}/{size}x{size}.jpg"),
            sizes: vec![160, 320, 480, 640, 750, 1080],
        }),
    }
}

fn texto_presente(valor: Option<String>) -> Option<String> {
    valor
        .map(|texto| texto.trim().to_owned())
        .filter(|texto| !texto.is_empty())
}

fn catalog_home_section(section: payloads::CatalogSection) -> CatalogHomeSection {
    let requires_session = section.needs_session();

    CatalogHomeSection {
        id: section.id,
        kind: section.kind,
        title: section.title,
        subtitle: section.subtitle,
        layout: section.layout,
        items: section.items.into_iter().map(catalog_home_item).collect(),
        next_cursor: section.next_cursor,
        requires_session,
    }
}

fn catalog_home_item(item: payloads::CatalogItem) -> CatalogHomeItem {
    CatalogHomeItem {
        item_type: item.item_type,
        id: item.id,
        title: item.title,
        subtitle: item.subtitle,
        image_id: item.image_id,
        quality: item.quality.map(|quality| quality.as_str().to_owned()),
        quality_tier: item.quality_tier,
        artist_id: item.artist_id,
        album_id: item.album_id,
        explicit: item.explicit,
    }
}

fn catalog_home_images(images: payloads::ImageTemplate) -> CatalogImageTemplate {
    CatalogImageTemplate {
        url: images.url,
        sizes: images.sizes,
    }
}

pub fn fake_catalog_home(feed: Option<&str>) -> Result<CatalogHomePage, EngineError> {
    match texto_presente(feed.map(str::to_owned)).as_deref() {
        None | Some("for_you") => Ok(fake_for_you_home()),
        Some("editorial") => Ok(fake_editorial_home()),
        Some("uploads") => Err(EngineError::new(
            "invalid_request",
            "feed uploads indisponível",
            false,
        )),
        Some(_) => Err(EngineError::new("invalid_request", "feed inválido", false)),
    }
}

fn fake_for_you_home() -> CatalogHomePage {
    let mut artistas = fake_home_section(
        "fake_popular_artists",
        "popular_artists",
        "Artistas populares",
        vec![
            fake_home_item(
                "artist",
                "fake-art-01",
                "Fake Artista Um",
                None,
                "art/fake-01",
                None,
            ),
            fake_home_item(
                "artist",
                "fake-art-02",
                "Fake Artista Dois",
                None,
                "art/fake-02",
                None,
            ),
            fake_home_item(
                "artist",
                "fake-art-03",
                "Fake Artista Três",
                None,
                "art/fake-03",
                None,
            ),
        ],
    );
    artistas.next_cursor = Some(String::from("fake-cur-popular-1"));

    let mut travada = fake_home_section(
        "fake_made_for_you",
        "generic",
        "Feito para você",
        Vec::new(),
    );
    travada.requires_session = true;

    CatalogHomePage {
        sections: vec![
            artistas,
            fake_home_section(
                "fake_featured_albums",
                "featured_albums",
                "Álbuns em destaque",
                vec![
                    fake_home_item(
                        "album",
                        "fake-album-01",
                        "Fake Álbum Um",
                        Some("Fake Artista Um"),
                        "alb/fake-01",
                        Some("LOSSLESS"),
                    ),
                    fake_home_item(
                        "album",
                        "fake-album-02",
                        "Fake Álbum Dois",
                        Some("Fake Artista Dois"),
                        "alb/fake-02",
                        None,
                    ),
                ],
            ),
            fake_home_section(
                "fake_featured_playlists",
                "featured_playlists",
                "Playlists em destaque",
                vec![fake_home_item(
                    "playlist",
                    "fake-playlist-01",
                    "Fake Playlist Pública",
                    Some("Editorial"),
                    "pl/fake-01",
                    None,
                )],
            ),
            travada,
        ],
        audience: Some(String::from("guest")),
        country: None,
        locale: None,
        images: Some(CatalogImageTemplate {
            url: String::from("https://images.example/images/{id}/{size}x{size}.jpg"),
            sizes: vec![80, 160, 320, 640, 1280],
        }),
    }
}

pub fn fake_catalog_explore() -> CatalogHomePage {
    CatalogHomePage {
        sections: vec![
            fake_home_section(
                "fake_explore_new",
                "new_releases",
                "Novidades",
                vec![
                    fake_home_item(
                        "album",
                        "fake-album-03",
                        "Fake Álbum Três",
                        Some("Fake Artista Dois"),
                        "alb/fake-03",
                        Some("HI_RES_LOSSLESS"),
                    ),
                    fake_home_item(
                        "album",
                        "fake-album-04",
                        "Fake Álbum Quatro",
                        Some("Fake Artista Três"),
                        "alb/fake-04",
                        Some("LOSSLESS"),
                    ),
                ],
            ),
            fake_home_list_section(
                "fake_explore_top",
                "top_hits",
                "Principais",
                vec![
                    fake_home_item(
                        "track",
                        "fake-track-01",
                        "Fake Faixa Um",
                        Some("Fake Artista Um"),
                        "alb/fake-01",
                        Some("LOSSLESS"),
                    ),
                    fake_home_item(
                        "track",
                        "fake-track-02",
                        "Fake Faixa Dois",
                        Some("Fake Artista Dois"),
                        "alb/fake-02",
                        None,
                    ),
                ],
            ),
            fake_home_section(
                "fake_explore_videos",
                "videos",
                "Vídeos",
                vec![CatalogHomeItem {
                    item_type: String::from("video"),
                    id: String::from("fake-video-01"),
                    title: String::from("Fake Clipe Um"),
                    subtitle: Some(String::from("Fake Artista Um")),
                    image_id: None,
                    quality: None,
                    quality_tier: None,
                    artist_id: Some(String::from("fake-art-01")),
                    album_id: None,
                    explicit: Some(false),
                }],
            ),
        ],
        audience: Some(String::from("guest")),
        country: None,
        locale: None,
        images: Some(CatalogImageTemplate {
            url: String::from("https://images.example/images/{id}/{size}x{size}.jpg"),
            sizes: vec![80, 160, 320, 640, 1280],
        }),
    }
}

fn fake_home_list_section(
    id: &str,
    kind: &str,
    title: &str,
    items: Vec<CatalogHomeItem>,
) -> CatalogHomeSection {
    CatalogHomeSection {
        layout: Some(String::from("list")),
        ..fake_home_section(id, kind, title, items)
    }
}

fn fake_home_section(
    id: &str,
    kind: &str,
    title: &str,
    items: Vec<CatalogHomeItem>,
) -> CatalogHomeSection {
    CatalogHomeSection {
        id: id.to_owned(),
        kind: kind.to_owned(),
        title: title.to_owned(),
        subtitle: None,
        layout: Some(String::from("grid")),
        items,
        next_cursor: None,
        requires_session: false,
    }
}

fn fake_editorial_home() -> CatalogHomePage {
    let mut recent = fake_home_section(
        "fake_staff_recently_played",
        "recently_played",
        "Ouvido recentemente",
        vec![
            fake_home_item(
                "album",
                "fake-album-01",
                "Fake Álbum Um",
                Some("Fake Artista Um"),
                "alb/fake-01",
                Some("LOSSLESS"),
            ),
            fake_home_item(
                "playlist",
                "fake-playlist-01",
                "Fake Playlist Pública",
                Some("Editorial"),
                "pl/fake-01",
                None,
            ),
        ],
    );
    recent.layout = Some(String::from("compact"));

    let mut picks = fake_home_section(
        "fake_staff_picks",
        "album_list",
        "Escolhas da equipe",
        vec![fake_home_item(
            "album",
            "fake-album-02",
            "Fake Álbum Dois",
            Some("Fake Artista Dois"),
            "alb/fake-02",
            None,
        )],
    );
    picks.next_cursor = Some(String::from("fake-cur-staff-1"));

    CatalogHomePage {
        sections: vec![recent, picks],
        audience: Some(String::from("guest")),
        country: None,
        locale: None,
        images: Some(CatalogImageTemplate {
            url: String::from("https://images.example/images/{id}/{size}x{size}.jpg"),
            sizes: vec![80, 160, 320, 640, 1280],
        }),
    }
}

fn fake_home_item(
    item_type: &str,
    id: &str,
    title: &str,
    subtitle: Option<&str>,
    image_id: &str,
    quality: Option<&str>,
) -> CatalogHomeItem {
    let artist_id = if item_type == "album" {
        Some(String::from("fake-art-01"))
    } else {
        None
    };
    CatalogHomeItem {
        item_type: item_type.to_owned(),
        id: id.to_owned(),
        title: title.to_owned(),
        subtitle: subtitle.map(str::to_owned),
        image_id: Some(image_id.to_owned()),
        quality: quality.map(str::to_owned),
        quality_tier: None,
        artist_id,
        album_id: None,
        explicit: Some(id.contains("01")),
    }
}

fn cover_setting_of(result: &Value, key: &str) -> Result<Value, EngineError> {
    let parsed: payloads::SettingsValue = serde_json::from_value(result.clone())
        .map_err(|_| EngineError::protocol("configuração inválida"))?;
    if parsed.key != key {
        return Err(EngineError::protocol("configuração inesperada"));
    }
    Ok(parsed.value)
}

pub fn cover_animated_of(result: &Value) -> Result<CoverAnimated, EngineError> {
    match cover_setting_of(result, talune_protocol::cover_settings::KEY_ANIMATED)? {
        Value::Bool(animated) => Ok(CoverAnimated { animated }),
        _ => Err(EngineError::protocol("capa animada inválida")),
    }
}

pub fn scrobble_status_of(result: &Value) -> Result<ScrobbleStatus, EngineError> {
    let status: payloads::ScrobbleStatus = serde_json::from_value(result.clone())
        .map_err(|_| EngineError::protocol("scrobble.status fora do contrato"))?;
    Ok(ScrobbleStatus {
        connected: status.connected,
        username: status.username,
        pending: status.pending,
        enabled: status.enabled,
    })
}

pub fn scrobble_challenge_of(result: &Value) -> Result<ScrobbleChallenge, EngineError> {
    let challenge: payloads::ScrobbleChallenge = serde_json::from_value(result.clone())
        .map_err(|_| EngineError::protocol("scrobble.login fora do contrato"))?;
    if challenge.login_id.trim().is_empty() {
        return Err(EngineError::protocol("scrobble.login fora do contrato"));
    }
    Ok(ScrobbleChallenge {
        login_id: challenge.login_id,
        expires_in: challenge.expires_in,
    })
}

pub fn scrobble_enabled_of(result: &Value) -> Result<ScrobbleEnabled, EngineError> {
    match cover_setting_of(result, talune_protocol::scrobble_settings::KEY_ENABLED)? {
        Value::Bool(enabled) => Ok(ScrobbleEnabled { enabled }),
        _ => Err(EngineError::protocol("scrobble.enabled inválido")),
    }
}

pub fn explicit_allow_of(result: &Value) -> Result<ExplicitAllow, EngineError> {
    match cover_setting_of(
        result,
        talune_protocol::content_settings::KEY_ALLOW_EXPLICIT,
    )? {
        Value::Bool(allowed) => Ok(ExplicitAllow { allowed }),
        _ => Err(EngineError::protocol("content.allow_explicit inválido")),
    }
}

pub fn crossfade_of(result: &Value) -> Result<CrossfadeState, EngineError> {
    let parsed: payloads::CrossfadeGetResult = serde_json::from_value(result.clone())
        .map_err(|_| EngineError::protocol("crossfade.get fora do contrato"))?;
    Ok(CrossfadeState { ms: parsed.ms })
}

pub fn auth_of(state: &Value) -> AuthStatus {
    let signed_in = state
        .get("logged_in")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    AuthStatus {
        signed_in,
        display_name: None,
    }
}

pub fn fake_auth_challenge(flow: &str) -> AuthChallenge {
    if flow == "external" {
        AuthChallenge {
            login_id: String::from("fake-login-external"),
            flow: String::from("external"),
            user_code: String::new(),
            verification_uri: String::from("https://login.example/authorize?response_type=code&client_id=fake-client&redirect_uri=https%3A%2F%2F127.0.0.1%3A8788%2Fcallback&code_challenge_method=S256&code_challenge=fake-challenge&state=fake-state"),
            verification_uri_complete: None,
            expires_in: 300,
            interval: 0,
        }
    } else {
        AuthChallenge {
            login_id: String::from("fake-login-device"),
            flow: String::from("device"),
            user_code: String::from("ABCD-EFGH"),
            verification_uri: String::from("https://link.example/device"),
            verification_uri_complete: Some(String::from("https://link.example/device/ABCD-EFGH")),
            expires_in: 300,
            interval: 5,
        }
    }
}

pub fn auth_challenge_of(challenge: &Value) -> Result<AuthChallenge, EngineError> {
    let login_id = challenge
        .get("login_id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .ok_or_else(|| EngineError::protocol("login sem login_id"))?;
    let flow = challenge
        .get("flow")
        .and_then(Value::as_str)
        .filter(|flow| !flow.is_empty())
        .ok_or_else(|| EngineError::protocol("login sem flow"))?;
    let user_code = challenge
        .get("user_code")
        .and_then(Value::as_str)
        .ok_or_else(|| EngineError::protocol("login sem user_code"))?;
    let verification_uri = challenge
        .get("verification_uri")
        .and_then(Value::as_str)
        .filter(|uri| !uri.is_empty())
        .ok_or_else(|| EngineError::protocol("login sem verification_uri"))?;
    let expires_in = challenge
        .get("expires_in")
        .and_then(Value::as_u64)
        .ok_or_else(|| EngineError::protocol("login sem expires_in"))?;
    let interval = challenge
        .get("interval")
        .and_then(Value::as_u64)
        .ok_or_else(|| EngineError::protocol("login sem interval"))?;
    Ok(AuthChallenge {
        login_id: login_id.to_owned(),
        flow: flow.to_owned(),
        user_code: user_code.to_owned(),
        verification_uri: verification_uri.to_owned(),
        verification_uri_complete: challenge
            .get("verification_uri_complete")
            .and_then(Value::as_str)
            .map(str::to_owned),
        expires_in,
        interval,
    })
}

fn search_track(entry: &Value) -> TrackSummary {
    TrackSummary {
        track_id: entry
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        title: entry
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        artist_name: entry
            .get("subtitle")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        duration_ms: entry
            .get("duration_ms")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        image_id: text_field(entry, "image_id")
            .filter(|id| !id.trim().is_empty() && !id.contains("://")),
        quality: text_field(entry, "quality"),
        quality_tier: text_field(entry, "quality_tier"),
        explicit: entry.get("explicit").and_then(Value::as_bool),
        artist_id: text_field(entry, "artist_id"),
        album_id: text_field(entry, "album_id"),
    }
}

#[cfg(any(windows, target_os = "linux"))]
async fn pipe_request(method: &str, params: Value) -> Result<Value, EngineError> {
    use talune_engine_pipe::Connector;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

    async fn exchange<C: Connector>(
        connector: &C,
        method: &str,
        params: &Value,
    ) -> Result<Value, EngineError> {
        let stream = connector
            .connect()
            .await
            .map_err(|_| EngineError::unavailable("taluned-win não está rodando"))?;
        let (read_half, mut writer) = tokio::io::split(stream);
        let mut reader = BufReader::new(read_half);
        let mut line = String::new();
        tokio::time::timeout(HELLO_TIMEOUT, reader.read_line(&mut line))
            .await
            .map_err(|_| EngineError::timeout())?
            .map_err(|_| EngineError::unavailable("pipe fechou antes do hello"))?;
        let hello: Value = serde_json::from_str(line.trim())
            .map_err(|_| EngineError::protocol("hello inválido"))?;
        if hello
            .get("protocol")
            .and_then(|protocol| protocol.get("major"))
            .and_then(Value::as_u64)
            != Some(ProtocolVersion::CURRENT.major as u64)
        {
            return Err(EngineError::protocol("protocolo incompatível"));
        }
        let current = ProtocolVersion::CURRENT;
        let capabilities: Vec<String> = talune_engine_pipe::CLIENT_CAPABILITIES
            .iter()
            .map(|capability| (*capability).to_owned())
            .collect();
        let client_hello = json!({
            "type": "hello",
            "protocol": {"major": current.major, "minor": current.minor},
            "client": {"name": "talune-client", "version": env!("CARGO_PKG_VERSION")},
            "capabilities": capabilities,
        });
        let mut out = serde_json::to_string(&client_hello)
            .map_err(|_| EngineError::protocol("hello não serializa"))?;
        out.push('\n');
        writer
            .write_all(out.as_bytes())
            .await
            .map_err(|_| EngineError::unavailable("falha ao escrever no pipe"))?;
        let body = json!({"type": "request", "id": 1, "method": method, "params": params});
        let mut out = serde_json::to_string(&body)
            .map_err(|_| EngineError::protocol("request não serializa"))?;
        out.push('\n');
        writer
            .write_all(out.as_bytes())
            .await
            .map_err(|_| EngineError::unavailable("falha ao escrever no pipe"))?;
        writer
            .flush()
            .await
            .map_err(|_| EngineError::unavailable("falha ao escrever no pipe"))?;
        loop {
            line.clear();
            tokio::time::timeout(REQUEST_TIMEOUT, reader.read_line(&mut line))
                .await
                .map_err(|_| EngineError::timeout())?
                .map_err(|_| EngineError::unavailable("pipe fechou antes da resposta"))?;
            if line.trim().is_empty() {
                continue;
            }
            let message: Value = serde_json::from_str(line.trim())
                .map_err(|_| EngineError::protocol("resposta inválida"))?;
            let is_response = message
                .get("type")
                .and_then(Value::as_str)
                .is_some_and(|kind| kind == "response")
                && message.get("id").and_then(Value::as_u64) == Some(1);
            if !is_response {
                continue;
            }
            if let Some(error) = message.get("error") {
                return Err(EngineError::from_wire(error));
            }
            return Ok(message.get("result").cloned().unwrap_or(Value::Null));
        }
    }

    #[cfg(windows)]
    let connector = talune_engine_pipe::PipeConnector::new();
    #[cfg(target_os = "linux")]
    let connector = talune_engine_pipe::UnixConnector::new()
        .map_err(|_| EngineError::unavailable("taluned-win não está rodando"))?;
    match exchange(&connector, method, &params).await {
        Err(EngineError { code, .. }) if code == "engine_unavailable" => {
            tokio::time::sleep(SPAWN_RETRY_DELAY).await;
            exchange(&connector, method, &params).await
        }
        outcome => outcome,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn cover_settings_map_the_wire_value_for_the_expected_key_only() {
        let animated =
            cover_animated_of(&json!({"key": "cover.animated", "value": false})).unwrap();
        assert!(!animated.animated);

        for wrong in [
            json!({"key": "cover.quality", "value": true}),
            json!({"key": "cover.animated", "value": "true"}),
            json!({"key": "cover.animated", "value": 1}),
            json!({"key": "cover.quality", "value": false}),
            json!({"key": "cover.animated"}),
            json!({"value": false}),
            Value::Null,
        ] {
            assert_eq!(
                cover_animated_of(&wrong).unwrap_err().code,
                "engine_protocol",
                "{wrong}"
            );
        }
    }

    #[test]
    fn scrobble_status_maps_connected_pending_and_enabled() {
        let status = scrobble_status_of(&json!({
            "connected": true,
            "username": "ouvinte42",
            "pending": 3,
            "enabled": true,
        }))
        .unwrap();
        assert!(status.connected);
        assert_eq!(status.username.as_deref(), Some("ouvinte42"));
        assert_eq!(status.pending, Some(3));
        assert_eq!(status.enabled, Some(true));

        let status = scrobble_status_of(&json!({"connected": false})).unwrap();
        assert!(!status.connected);
        assert_eq!(status.username, None);
        assert_eq!(status.pending, None);
        assert_eq!(status.enabled, None);
    }

    #[test]
    fn scrobble_challenge_strips_the_verification_uri() {
        let challenge = scrobble_challenge_of(&json!({
            "login_id": "scrobble-0001",
            "verification_uri": "https://www.last.fm/api/auth/?api_key=x&token=y",
            "expires_in": 300,
        }))
        .unwrap();
        assert_eq!(challenge.login_id, "scrobble-0001");
        assert_eq!(challenge.expires_in, 300);

        for wrong in [
            json!({"login_id": "", "verification_uri": "u", "expires_in": 300}),
            json!({"verification_uri": "u", "expires_in": 300}),
            Value::Null,
        ] {
            assert_eq!(
                scrobble_challenge_of(&wrong).unwrap_err().code,
                "engine_protocol",
                "{wrong}"
            );
        }
    }

    #[test]
    fn scrobble_enabled_maps_the_wire_value_for_the_expected_key_only() {
        let enabled =
            scrobble_enabled_of(&json!({"key": "scrobble.enabled", "value": true})).unwrap();
        assert!(enabled.enabled);

        for wrong in [
            json!({"key": "cover.animated", "value": true}),
            json!({"key": "scrobble.enabled", "value": "true"}),
            json!({"key": "scrobble.enabled"}),
            json!({"value": true}),
            Value::Null,
        ] {
            assert_eq!(
                scrobble_enabled_of(&wrong).unwrap_err().code,
                "engine_protocol",
                "{wrong}"
            );
        }
    }

    #[test]
    fn library_recents_maps_days_and_entries_in_wire_order() {
        let days = library_recents_of(&json!({
            "days": [{
                "date": "2026-11-09",
                "entries": [{
                    "kind": "album",
                    "title": "Maré de Vidro",
                    "subtitle": "Íris Cobalto",
                    "item_type": "album",
                    "item_id": "10",
                    "image_id": "aa-bb",
                    "play_count": 3,
                    "last_played_at": 1_762_700_000
                }]
            }]
        }))
        .expect("recents");

        assert_eq!(days.len(), 1);
        assert_eq!(days[0].date, "2026-11-09");
        let entry = &days[0].entries[0];
        assert_eq!(entry.item_id.as_deref(), Some("10"));
        assert_eq!(entry.image_id.as_deref(), Some("aa-bb"));
        assert_eq!(entry.play_count, 3);
    }

    #[test]
    fn library_recents_rejects_a_result_outside_the_contract() {
        assert!(library_recents_of(&json!({"days": "x"})).is_err());
    }

    #[test]
    fn library_history_maps_plays_in_wire_order_and_keeps_the_cursor() {
        let page = library_history_of(&json!({
            "items": [
                {
                    "play_id": 42,
                    "track_id": 3001,
                    "title": "Faixa Um",
                    "artist": "Artista Alfa",
                    "album": "Álbum Um",
                    "album_id": "2001",
                    "image_id": "alb/2001",
                    "duration_ms": 215000,
                    "played_at": 1760000000000u64
                },
                {
                    "play_id": 41,
                    "track_id": 3001,
                    "played_at": 1759990000000u64
                }
            ],
            "next_cursor": "1759990000000:41"
        }))
        .expect("history");

        assert_eq!(page.items.len(), 2);
        assert_eq!(page.items[0].play_id, 42);
        assert_eq!(page.items[0].track_id, "3001");
        assert_eq!(page.items[0].title.as_deref(), Some("Faixa Um"));
        assert_eq!(page.items[0].album_id.as_deref(), Some("2001"));
        assert_eq!(page.items[0].played_at, 1760000000000);
        assert_eq!(page.items[1].play_id, 41);
        assert_eq!(page.items[1].title, None);
        assert_eq!(page.next_cursor.as_deref(), Some("1759990000000:41"));
    }

    #[test]
    fn library_history_rejects_a_result_outside_the_contract() {
        for wrong in [
            json!({"items": "x"}),
            json!({"items": [{"play_id": 42, "track_id": 3001}]}),
            json!({"items": [], "next_cursor": 42}),
        ] {
            assert_eq!(
                library_history_of(&wrong).unwrap_err().code,
                "engine_protocol"
            );
        }
    }

    #[test]
    fn library_recent_albums_maps_saved_and_liked_entries_without_reordering() {
        let page = library_recent_albums_of(&json!({
            "items": [
                {
                    "album": {"type": "album", "id": "2002", "title": "Álbum Dois"},
                    "album_saved": false,
                    "added_at": 1760000000000u64,
                    "tracks": [
                        {"type": "track", "id": "3005", "title": "Faixa Cinco", "track_number": 5},
                        {"type": "track", "id": "3002", "title": "Faixa Dois", "track_number": 2}
                    ]
                },
                {
                    "album": {"type": "album", "id": "2001", "title": "Álbum Um"},
                    "album_saved": true,
                    "added_at": 1759900000000u64
                }
            ],
            "total": 2
        }))
        .expect("recent albums");

        assert_eq!(page.total, 2);
        assert_eq!(page.items[0].album.id, "2002");
        assert!(!page.items[0].album_saved);
        assert_eq!(page.items[0].tracks.len(), 2);
        assert_eq!(page.items[0].tracks[0].id, "3005");
        assert_eq!(page.items[0].tracks[1].id, "3002");
        assert!(page.items[1].album_saved);
        assert!(page.items[1].tracks.is_empty());
        let saved = serde_json::to_value(&page.items[1]).expect("serialize saved");
        assert!(saved.get("tracks").is_none());
    }

    #[test]
    fn library_recent_albums_rejects_a_result_outside_the_contract() {
        for wrong in [
            json!({"items": "x", "total": 0}),
            json!({"items": [{"album": {"type": "album"}, "album_saved": true, "added_at": 1}], "total": 1}),
            json!({"items": [], "total": "x"}),
        ] {
            assert_eq!(
                library_recent_albums_of(&wrong).unwrap_err().code,
                "engine_protocol"
            );
        }
    }

    #[test]
    fn library_page_maps_the_contract_items_and_total() {
        let page = library_page_of(&json!({
            "items": [
                {
                    "type": "album",
                    "id": "10",
                    "title": "Maré de Vidro",
                    "subtitle": "Íris Cobalto",
                    "image_id": "aa/bb",
                    "release_date": "2026-03-15",
                    "item_count": 5,
                    "quality": "HI_RES_LOSSLESS",
                    "quality_tier": "hi_res_192",
                    "artist_id": "20",
                    "album_id": "10"
                },
                {
                    "type": "track",
                    "id": "30",
                    "title": "Fio de Luz",
                    "subtitle": "Íris Cobalto",
                    "duration_ms": 252000,
                    "explicit": false,
                    "album_id": "10"
                }
            ],
            "total": 42
        }))
        .expect("pagina");

        assert_eq!(page.total, 42);
        assert_eq!(page.items.len(), 2);
        assert_eq!(page.items[0].item_type, "album");
        assert_eq!(page.items[0].quality.as_deref(), Some("HI_RES_LOSSLESS"));
        assert_eq!(page.items[1].duration_ms, Some(252000));
        assert_eq!(page.items[1].explicit, Some(false));
    }

    #[test]
    fn library_page_rejects_a_result_outside_the_contract() {
        assert_eq!(
            library_page_of(&json!({"items": "nope"})).unwrap_err().code,
            "engine_protocol"
        );
    }

    #[test]
    fn library_page_carries_the_saved_flag_from_the_core() {
        let page = library_page_of(&json!({
            "items": [
                {"type": "track", "id": "1", "title": "A", "saved": true},
                {"type": "track", "id": "2", "title": "B"}
            ],
            "total": 2
        }))
        .unwrap();

        assert_eq!(page.items[0].saved, Some(true));
        assert_eq!(page.items[1].saved, None);
    }

    #[test]
    fn library_save_result_maps_the_wire_result() {
        let result =
            library_save_result_of(&json!({"kind": "track", "id": "7", "saved": true})).unwrap();

        assert_eq!(result.kind, "track");
        assert_eq!(result.id, "7");
        assert!(result.saved);
        assert_eq!(
            library_save_result_of(&json!({"kind": "track"}))
                .unwrap_err()
                .code,
            "engine_protocol"
        );
    }

    #[test]
    fn fake_library_save_result_echoes_the_request() {
        let result = fake_library_save_result("album", "9", false);

        assert_eq!(result.kind, "album");
        assert_eq!(result.id, "9");
        assert!(!result.saved);
    }

    #[test]
    fn library_stats_and_sync_default_missing_counts_to_zero() {
        let stats = library_stats_of(&json!({"tracks": 3, "albums": 2}));

        assert_eq!(stats.tracks, 3);
        assert_eq!(stats.albums, 2);
        assert_eq!(stats.artists, 0);
        assert_eq!(stats.playlists, 0);
        assert_eq!(stats.downloads, 0);
        assert_eq!(stats.history, 0);

        let sync = library_sync_of(&json!({"tracks": 3, "albums": 2, "artists": 1}));

        assert_eq!(sync.tracks, 3);
        assert_eq!(sync.albums, 2);
        assert_eq!(sync.artists, 1);
        assert_eq!(sync.playlists, 0);
    }

    #[test]
    fn album_item_carries_the_video_cover_id_and_no_url() {
        let mut item = payloads::CatalogItem::new("album", "1", "Album");
        item.video_cover_id = Some(String::from("aa/bb/cc"));
        let dto = catalog_detail_item(item);
        assert_eq!(dto.video_cover_id.as_deref(), Some("aa/bb/cc"));
        let wire = serde_json::to_string(&dto).unwrap();
        assert!(wire.contains("\"videoCoverId\":\"aa/bb/cc\""));
        assert!(!wire.contains("://"));

        let sem = catalog_detail_item(payloads::CatalogItem::new("album", "2", "Sem"));
        assert_eq!(sem.video_cover_id, None);
    }

    #[test]
    fn status_maps_playing_track_and_position() {
        let status = queue_status_of(&json!({
            "status": "Playing",
            "track_id": 14234195,
            "position_ms": 12000,
            "duration_ms": 183000
        }))
        .expect("status");
        assert_eq!(status.track_id, "14234195");
        assert_eq!(status.position_ms, 12000);
        assert_eq!(status.duration_ms, 183000);
        assert!(status.is_playing);
        assert_eq!(status.volume, None);
        assert_eq!(status.volume_forced, None);
    }

    #[test]
    fn source_without_kind_or_title_is_dropped() {
        let status = queue_status_of(&json!({
            "status": "Paused",
            "track_id": 7,
            "position_ms": 10,
            "duration_ms": 20,
            "source": {"title": "Só título"}
        }))
        .expect("status");

        assert_eq!(status.source, None);
    }

    #[test]
    fn status_keeps_ready_fields_and_drops_bit_perfect() {
        let status = queue_status_of(&json!({
            "status": "Paused",
            "track_id": 7,
            "position_ms": 10,
            "duration_ms": 20,
            "volume": 0.4,
            "volume_forced": true,
            "repeat": "Off",
            "quality_label": "Lossless",
            "quality_tier": "hi_res",
            "buffering": false,
            "bit_perfect": true,
            "source": {"kind": "album", "title": "Álbum"},
            "error": null
        }))
        .expect("status");
        assert_eq!(status.volume, Some(0.4));
        assert_eq!(status.volume_forced, Some(true));
        assert_eq!(status.repeat.as_deref(), Some("Off"));
        assert_eq!(status.quality_label.as_deref(), Some("Lossless"));
        assert_eq!(status.quality_tier.as_deref(), Some("hi_res"));
        let source = status.source.as_ref().expect("source");
        assert_eq!(source.kind, "album");
        assert_eq!(source.title, "Álbum");
        assert_eq!(source.item_type, None);
        assert_eq!(source.item_id, None);
        assert_eq!(status.buffering, Some(false));
        let encoded = serde_json::to_value(&status).expect("json");
        assert!(encoded.get("bitPerfect").is_none());
        assert!(encoded.get("bit_perfect").is_none());
    }

    #[test]
    fn track_ref_maps_detail_and_drops_unknown_keys() {
        let body = json!({
            "id": 99,
            "title": "Faixa",
            "artist": "Artista",
            "album": "Álbum",
            "artist_id": "10",
            "album_id": "20",
            "image_id": "ab-cd",
            "duration_ms": 180000,
            "images": {"url": "https://images.example/{id}/{size}x{size}.jpg", "sizes": [80, 160]},
            "qualities": ["LOW", "HIGH", "LOSSLESS"],
            "url": "descartada"
        });
        let dto = track_ref("99", &body);
        let encoded = serde_json::to_value(&dto).expect("json");
        assert_eq!(
            encoded,
            json!({
                "trackId": "99",
                "title": "Faixa",
                "artist": "Artista",
                "album": "Álbum",
                "artistId": "10",
                "albumId": "20",
                "artists": [],
                "imageId": "ab-cd",
                "images": {"url": "https://images.example/{id}/{size}x{size}.jpg", "sizes": [80, 160]},
                "durationMs": 180000,
                "qualities": ["LOW", "HIGH", "LOSSLESS"]
            })
        );
    }

    #[test]
    fn track_ref_maps_artists_and_drops_blank_ones() {
        let body = json!({
            "id": 99,
            "title": "Faixa",
            "artist": "Vidro",
            "album": "Álbum",
            "duration_ms": 1000,
            "artists": [
                {"id": "7", "name": "Vidro"},
                {"id": " ", "name": "Sem id"}
            ]
        });
        let encoded = serde_json::to_value(track_ref("99", &body)).expect("json");
        assert_eq!(encoded["artists"], json!([{"id": "7", "name": "Vidro"}]));
    }

    #[test]
    fn track_ref_without_detail_keeps_only_the_id() {
        let dto = track_ref("99", &json!({}));
        let encoded = serde_json::to_value(&dto).expect("json");
        assert_eq!(
            encoded,
            json!({
                "trackId": "99",
                "title": null,
                "artist": null,
                "album": null,
                "artistId": null,
                "albumId": null,
                "artists": [],
                "imageId": null,
                "images": null,
                "durationMs": null,
                "qualities": []
            })
        );
    }

    #[test]
    fn merge_event_without_remembered_status_ignores_partial_events() {
        assert!(merge_event(
            None,
            talune_protocol::events::POSITION,
            &json!({"position_ms": 2500})
        )
        .is_none());
        assert!(merge_event(
            None,
            talune_protocol::events::PLAYBACK_STATE,
            &json!({"status": "Playing"})
        )
        .is_none());
        let started = merge_event(
            None,
            talune_protocol::events::TRACK_STARTED,
            &json!({"track_id": 7, "duration_ms": 200000}),
        )
        .expect("started");
        assert_eq!(started.track_id, "7");
    }

    #[test]
    fn merge_event_keeps_volume_and_track_from_remembered_status() {
        let remembered = queue_status_of(&json!({
            "status": "Playing",
            "track_id": 7,
            "position_ms": 1000,
            "duration_ms": 200000,
            "volume": 0.3,
            "volume_forced": false
        }))
        .expect("status");
        let first = merge_event(
            Some(&remembered),
            talune_protocol::events::POSITION,
            &json!({"position_ms": 2000}),
        )
        .expect("first");
        let second = merge_event(
            Some(&first),
            talune_protocol::events::POSITION,
            &json!({"position_ms": 3000}),
        )
        .expect("second");
        assert_eq!(second.track_id, "7");
        assert_eq!(second.volume, Some(0.3));
        assert_eq!(second.volume_forced, Some(false));
        assert_eq!(second.position_ms, 3000);
    }

    #[test]
    fn status_reads_saved_and_defaults_to_unknown() {
        let marked = queue_status_of(&json!({
            "status": "Playing",
            "track_id": 7,
            "position_ms": 1000,
            "duration_ms": 200000,
            "saved": true
        }))
        .expect("status");
        assert_eq!(marked.saved, Some(true));

        let unmarked = queue_status_of(&json!({
            "status": "Playing",
            "track_id": 7,
            "position_ms": 1000,
            "duration_ms": 200000
        }))
        .expect("status");
        assert_eq!(unmarked.saved, None);
    }

    #[test]
    fn track_started_replaces_saved_and_other_events_keep_it() {
        let base = queue_status_of(&json!({
            "status": "Playing",
            "track_id": 7,
            "position_ms": 1000,
            "duration_ms": 200000,
            "saved": true
        }))
        .expect("status");
        let next = merge_event(
            Some(&base),
            talune_protocol::events::TRACK_STARTED,
            &json!({"track_id": 8, "duration_ms": 200000, "saved": false}),
        )
        .expect("started");
        assert_eq!(next.track_id, "8");
        assert_eq!(next.saved, Some(false));

        let aged = merge_event(
            Some(&base),
            talune_protocol::events::TRACK_STARTED,
            &json!({"track_id": 9, "duration_ms": 200000}),
        )
        .expect("started");
        assert_eq!(aged.saved, None);

        let kept = merge_event(
            Some(&base),
            talune_protocol::events::POSITION,
            &json!({"position_ms": 2000}),
        )
        .expect("position");
        assert_eq!(kept.saved, Some(true));
    }

    #[test]
    fn queue_view_stringifies_track_ids_and_keeps_shuffle_flag() {
        let view = queue_view_of(&json!({
            "tracks": [11, 12],
            "index": 1,
            "shuffled": true,
            "seed": 4,
            "source": {"kind": "playlist", "title": "Fila", "item_type": "playlist", "item_id": "pl-9"}
        }));
        assert_eq!(view.track_ids, ["11", "12"]);
        assert_eq!(view.index, 1);
        assert_eq!(view.shuffled, Some(true));
        let source = view.source.as_ref().expect("source");
        assert_eq!(source.kind, "playlist");
        assert_eq!(source.title, "Fila");
        assert_eq!(source.item_type.as_deref(), Some("playlist"));
        assert_eq!(source.item_id.as_deref(), Some("pl-9"));
        assert_eq!(view.source_title.as_deref(), Some("Fila"));
        assert_eq!(view.source_kind.as_deref(), Some("playlist"));
        assert_eq!(view.source_item_type.as_deref(), Some("playlist"));
        assert_eq!(view.source_item_id.as_deref(), Some("pl-9"));
        let encoded = serde_json::to_value(&view).expect("json");
        assert!(encoded.get("seed").is_none());
    }

    #[test]
    fn queue_changed_maps_length_and_index() {
        let changed = queue_changed_of(&json!({"length": 12, "index": 3})).expect("evento");
        assert_eq!(changed.length, 12);
        assert_eq!(changed.index, 3);
        assert!(queue_changed_of(&json!({"index": 3})).is_none());
    }

    #[test]
    fn devices_keep_id_name_and_default_only() {
        let devices = devices_of(&json!([
            {"id": "a", "name": "Alto-falante", "is_default": true, "token": "nope"}
        ]));
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].id, "a");
        assert!(devices[0].is_default);
        let encoded = serde_json::to_value(&devices).expect("json");
        assert!(encoded[0].get("token").is_none());
    }

    #[test]
    fn status_without_a_track_is_stopped_with_empty_id() {
        let status = queue_status_of(&json!({
            "status": "Stopped",
            "track_id": null,
            "position_ms": 0,
            "duration_ms": 0
        }))
        .expect("status");
        assert_eq!(status.track_id, "");
        assert!(!status.is_playing);
    }

    #[test]
    fn status_without_position_is_a_protocol_error() {
        let error = queue_status_of(&json!({"status": "Playing"})).expect_err("sem position");
        assert_eq!(error.code, "engine_protocol");
    }

    #[test]
    fn search_entries_become_track_summaries() {
        let results = catalog_of(&json!({
            "tracks": [
                {"id": "11", "title": "Faixa", "subtitle": "Artista"},
                {"id": "12", "title": "Outra", "subtitle": ""}
            ]
        }));
        assert_eq!(results.tracks.len(), 2);
        assert_eq!(results.tracks[0].track_id, "11");
        assert_eq!(results.tracks[0].artist_name, "Artista");
        assert_eq!(results.tracks[1].duration_ms, 0);
    }

    #[test]
    fn auth_state_maps_logged_in_without_a_display_name() {
        let signed_in = auth_of(&json!({"logged_in": true}));
        assert!(signed_in.signed_in);
        assert_eq!(signed_in.display_name, None);
        let signed_out = auth_of(&json!({"logged_in": false}));
        assert!(!signed_out.signed_in);
    }

    #[test]
    fn auth_challenge_maps_device_without_secrets() {
        let challenge = auth_challenge_of(&json!({
            "login_id": "login-0001",
            "flow": "device",
            "user_code": "ABCD-EFGH",
            "verification_uri": "https://link.example/device",
            "verification_uri_complete": "https://link.example/device/ABCD-EFGH",
            "expires_in": 300,
            "interval": 5,
            "device_code": "segredo",
            "token": "segredo"
        }))
        .expect("challenge");
        assert_eq!(challenge.login_id, "login-0001");
        assert_eq!(challenge.flow, "device");
        assert_eq!(challenge.user_code, "ABCD-EFGH");
        assert_eq!(
            challenge.verification_uri_complete.as_deref(),
            Some("https://link.example/device/ABCD-EFGH")
        );
        assert_eq!(challenge.expires_in, 300);
        assert_eq!(challenge.interval, 5);
        let encoded = serde_json::to_value(&challenge).expect("json");
        assert_eq!(
            encoded,
            json!({
                "loginId": "login-0001",
                "flow": "device",
                "userCode": "ABCD-EFGH",
                "verificationUri": "https://link.example/device",
                "verificationUriComplete": "https://link.example/device/ABCD-EFGH",
                "expiresIn": 300,
                "interval": 5
            })
        );
    }

    #[test]
    fn auth_challenge_maps_external_with_empty_user_code() {
        let challenge = auth_challenge_of(&json!({
            "login_id": "login-0002",
            "flow": "external",
            "user_code": "",
            "verification_uri": "https://login.example/authorize?response_type=code",
            "verification_uri_complete": null,
            "expires_in": 300,
            "interval": 0
        }))
        .expect("challenge");
        assert_eq!(challenge.flow, "external");
        assert_eq!(challenge.user_code, "");
        assert_eq!(challenge.verification_uri_complete, None);
        assert_eq!(challenge.expires_in, 300);
        assert_eq!(challenge.interval, 0);
    }

    #[test]
    fn auth_challenge_without_login_id_is_a_protocol_error() {
        let error = auth_challenge_of(&json!({
            "login_id": "",
            "flow": "device",
            "user_code": "ABCD-EFGH",
            "verification_uri": "https://link.example/device",
            "expires_in": 300,
            "interval": 5
        }))
        .expect_err("sem login_id");
        assert_eq!(error.code, "engine_protocol");
    }

    #[test]
    fn complete_result_maps_logged_in_and_drops_secrets() {
        let signed_in = auth_of(&json!({
            "logged_in": true,
            "tier": "LOSSLESS",
            "country": "BR",
            "token": "segredo",
            "device_code": "segredo",
            "signed_url": "https://example.invalid/stream?sig=segredo"
        }));
        assert!(signed_in.signed_in);
        assert_eq!(signed_in.display_name, None);
        let encoded = serde_json::to_value(&signed_in).expect("json");
        assert_eq!(encoded, json!({"signedIn": true, "displayName": null}));
    }

    #[test]
    fn logout_result_is_signed_out_without_secrets() {
        let signed_out = auth_of(&json!({"logged_in": false}));
        assert!(!signed_out.signed_in);
        assert_eq!(signed_out.display_name, None);
        let encoded = serde_json::to_value(&signed_out).expect("json");
        assert_eq!(encoded, json!({"signedIn": false, "displayName": null}));
    }

    #[test]
    fn fake_auth_challenge_covers_device_and_external() {
        let device = fake_auth_challenge("device");
        assert_eq!(device.flow, "device");
        assert!(!device.user_code.is_empty());
        assert!(device.verification_uri.starts_with("https://"));
        assert!(device.interval > 0);
        let external = fake_auth_challenge("external");
        assert_eq!(external.flow, "external");
        assert_eq!(external.user_code, "");
        assert_eq!(external.expires_in, 300);
        assert_eq!(external.interval, 0);
        assert!(external.verification_uri.starts_with("https://"));
        for dto in [device, external] {
            let encoded = serde_json::to_value(&dto).expect("json");
            for key in [
                "device_code",
                "deviceCode",
                "access_token",
                "accessToken",
                "refresh_token",
                "refreshToken",
                "code_verifier",
                "codeVerifier",
                "signed_url",
                "signedUrl",
            ] {
                assert!(encoded.get(key).is_none(), "fake expõe {key}");
            }
        }
    }

    #[cfg(windows)]
    #[test]
    fn wire_errors_keep_code_message_and_retryable() {
        let error = EngineError::from_wire(&json!({
            "code": "unsupported_method",
            "message": "método não suportado",
            "retryable": true
        }));
        assert_eq!(error.code, "unsupported_method");
        assert!(error.retryable);
    }

    fn fixture_result(fixture: &str) -> Value {
        serde_json::from_str::<Value>(fixture).expect("fixture válida")["result"].clone()
    }

    #[test]
    fn catalog_home_maps_the_guest_fixture() {
        let page = catalog_home_of(&fixture_result(include_str!(
            "../tests/fixtures/responses/catalog.home.json"
        )))
        .expect("catalog.home");

        assert_eq!(page.sections.len(), 4);

        let artistas = &page.sections[0];
        assert_eq!(artistas.id, "popular_artists");
        assert_eq!(artistas.kind, "popular_artists");
        assert_eq!(artistas.title, "Artistas populares");
        assert_eq!(artistas.layout.as_deref(), Some("grid"));
        assert_eq!(artistas.next_cursor.as_deref(), Some("cur-popular-1"));
        assert!(!artistas.requires_session);
        assert_eq!(artistas.items[0].item_type, "artist");
        assert_eq!(artistas.items[0].image_id.as_deref(), Some("art/1001"));

        let albuns = &page.sections[1];
        assert_eq!(albuns.items[0].title, "Álbum Um");
        assert_eq!(albuns.items[0].subtitle.as_deref(), Some("Artista Alfa"));
        assert_eq!(albuns.items[0].quality.as_deref(), Some("LOSSLESS"));

        let travada = page.sections.last().expect("seção travada");
        assert!(travada.requires_session);
        assert!(travada.items.is_empty());
        assert!(travada.next_cursor.is_none());

        assert_eq!(page.audience.as_deref(), Some("guest"));
        assert_eq!(page.country.as_deref(), Some("BR"));
        assert_eq!(page.locale.as_deref(), Some("pt-BR"));

        let images = page.images.expect("template de capa");
        assert!(images.url.contains("{id}"));
        assert_eq!(images.sizes.first().copied(), Some(80));
    }

    #[test]
    fn catalog_home_track_item_keeps_the_album_id() {
        let page = catalog_home_of(&json!({
            "sections": [{
                "id": "spotlighted_uploads",
                "kind": "track_list",
                "title": "Spotlighted Uploads",
                "layout": "list",
                "items": [{
                    "type": "track",
                    "id": "568804359",
                    "title": "Wilderness Of Lovers",
                    "subtitle": "MOKOŠ",
                    "image_id": "5e73bdd3/08b4/4ffe/97ca/193985106166",
                    "quality": "HI_RES_LOSSLESS",
                    "quality_tier": "hi_res",
                    "duration_ms": 220000,
                    "track_number": 1,
                    "volume_number": 1,
                    "explicit": false,
                    "artist_id": "87947295",
                    "album_id": "568804358"
                }]
            }]
        }))
        .expect("catalog.home");

        let item = &page.sections[0].items[0];
        assert_eq!(item.album_id.as_deref(), Some("568804358"));

        let encoded = serde_json::to_value(&page).expect("json");
        assert_eq!(
            encoded["sections"][0]["items"][0]["albumId"],
            json!("568804358")
        );
    }

    #[test]
    fn catalog_home_maps_the_user_fixture() {
        let page = catalog_home_of(&fixture_result(include_str!(
            "../tests/fixtures/responses/catalog.home.user.json"
        )))
        .expect("catalog.home");

        assert_eq!(page.audience.as_deref(), Some("user"));

        let feita_para_voce = page
            .sections
            .iter()
            .find(|section| section.id == "made_for_you")
            .expect("seção da sessão");
        assert_eq!(feita_para_voce.items[0].title, "Minha Playlist");
        assert!(!feita_para_voce.requires_session);
    }

    #[test]
    fn catalog_home_dto_carries_no_secret() {
        let page = catalog_home_of(&fixture_result(include_str!(
            "../tests/fixtures/responses/catalog.home.json"
        )))
        .expect("catalog.home");
        let encoded = serde_json::to_string(&page).expect("serializa");

        for proibido in [
            "signed",
            "token",
            "secret",
            "email",
            "device_code",
            "verifier",
        ] {
            assert!(!encoded.contains(proibido), "DTO expõe {proibido}");
        }
    }

    #[test]
    fn catalog_home_without_sections_is_a_protocol_error() {
        let error = catalog_home_of(&json!({"audience": "guest"})).expect_err("erro");

        assert_eq!(error.code, "engine_protocol");
        assert!(!error.retryable);
    }

    #[test]
    fn catalog_home_item_without_title_is_a_protocol_error() {
        let page = json!({
            "sections": [{
                "id": "featured_albums",
                "kind": "featured_albums",
                "title": "Álbuns em destaque",
                "items": [{"type": "album", "id": "2001"}]
            }]
        });

        assert_eq!(
            catalog_home_of(&page).expect_err("erro").code,
            "engine_protocol"
        );
    }

    #[test]
    fn catalog_home_params_send_only_what_was_asked() {
        assert_eq!(
            catalog_home_params(None, None, None, None).expect("params"),
            json!({})
        );
        assert_eq!(
            catalog_home_params(
                Some(String::from(" editorial ")),
                Some(20),
                Some(String::from(" BR ")),
                Some(String::from("pt-BR"))
            )
            .expect("params"),
            json!({"feed": "editorial", "limit": 20, "country": "BR", "locale": "pt-BR"})
        );
        assert_eq!(
            catalog_home_params(
                Some(String::from("   ")),
                None,
                Some(String::from("   ")),
                Some(String::new())
            )
            .expect("params"),
            json!({})
        );
    }

    #[test]
    fn catalog_home_params_reject_limits_outside_one_to_a_hundred() {
        for limit in [0, 101] {
            let error = catalog_home_params(None, Some(limit), None, None).expect_err("limite");
            assert_eq!(error.code, "catalog_limit");
            assert!(!error.retryable);
        }

        assert!(catalog_home_params(None, Some(1), None, None).is_ok());
        assert!(catalog_home_params(None, Some(100), None, None).is_ok());
    }

    #[test]
    fn catalog_explore_maps_the_fixture() {
        let page = catalog_explore_of(&fixture_result(include_str!(
            "../tests/fixtures/responses/catalog.explore.json"
        )))
        .expect("catalog.explore");

        assert_eq!(page.sections.len(), 2);
        assert_eq!(page.sections[0].id, "explore.new");
        assert_eq!(page.sections[0].kind, "new_releases");
        assert_eq!(page.sections[0].title, "Novidades");
        assert_eq!(page.sections[0].items[0].item_type, "album");
        assert_eq!(page.sections[1].kind, "top_hits");
        assert_eq!(page.audience.as_deref(), Some("guest"));
        assert!(page.images.is_some());
    }

    #[test]
    fn catalog_explore_params_send_only_what_was_asked() {
        assert_eq!(
            catalog_explore_params(None, None, None).expect("params"),
            json!({})
        );
        assert_eq!(
            catalog_explore_params(
                Some(20),
                Some(String::from(" BR ")),
                Some(String::from("pt-BR"))
            )
            .expect("params"),
            json!({"limit": 20, "country": "BR", "locale": "pt-BR"})
        );
        assert_eq!(
            catalog_explore_params(None, Some(String::from("   ")), None).expect("params"),
            json!({})
        );
    }

    #[test]
    fn catalog_explore_params_reject_limits_outside_one_to_a_hundred() {
        for limit in [0, 101] {
            let error = catalog_explore_params(Some(limit), None, None).expect_err("limite");
            assert_eq!(error.code, "catalog_limit");
            assert!(!error.retryable);
        }
    }

    #[test]
    fn fake_catalog_explore_serves_new_top_and_videos() {
        let page = fake_catalog_explore();
        let kinds: Vec<&str> = page
            .sections
            .iter()
            .map(|secao| secao.kind.as_str())
            .collect();

        assert_eq!(kinds, vec!["new_releases", "top_hits", "videos"]);
        assert_eq!(page.sections[1].layout.as_deref(), Some("list"));

        let video = page
            .sections
            .iter()
            .find(|secao| secao.kind == "videos")
            .and_then(|secao| secao.items.first())
            .expect("vídeo");
        assert_eq!(video.item_type, "video");
        assert!(video.image_id.is_none(), "thumbnail 16:9 não vira image_id");

        for secao in &page.sections {
            for item in &secao.items {
                assert!(
                    item.id.starts_with("fake-"),
                    "id fictício marcado: {}",
                    item.id
                );
            }
        }
    }

    #[test]
    fn catalog_explore_dto_carries_no_secret() {
        let page = fake_catalog_explore();
        let encoded = serde_json::to_string(&page).expect("serializa");

        for proibido in [
            "signed",
            "token",
            "secret",
            "email",
            "device_code",
            "verifier",
        ] {
            assert!(!encoded.contains(proibido), "DTO expõe {proibido}");
        }
    }

    #[test]
    fn catalog_more_params_send_cursor_and_optional_limit() {
        assert_eq!(
            catalog_more_params(String::from(" cur-1 "), None).expect("params"),
            json!({"cursor": "cur-1"})
        );
        assert_eq!(
            catalog_more_params(String::from("cur-1"), Some(50)).expect("params"),
            json!({"cursor": "cur-1", "limit": 50})
        );
    }

    #[test]
    fn catalog_more_params_reject_empty_cursor_and_bad_limit() {
        let error = catalog_more_params(String::from("   "), None).expect_err("cursor");
        assert_eq!(error.code, "catalog_invalid_cursor");
        assert!(!error.retryable);

        for limit in [0, 101] {
            let error =
                catalog_more_params(String::from("cur-1"), Some(limit)).expect_err("limite");
            assert_eq!(error.code, "catalog_limit");
        }
    }

    #[test]
    fn collection_mixes_params_send_limit_and_cursor_only_when_present() {
        assert_eq!(
            collection_mixes_params(None, None).expect("params"),
            json!({})
        );
        assert_eq!(
            collection_mixes_params(Some(20), None).expect("params"),
            json!({"limit": 20})
        );
        assert_eq!(
            collection_mixes_params(None, Some(String::from(" cur-mixes-2 "))).expect("params"),
            json!({"cursor": "cur-mixes-2"})
        );
        assert_eq!(
            collection_mixes_params(Some(10), Some(String::from("cur-mixes-2"))).expect("params"),
            json!({"limit": 10, "cursor": "cur-mixes-2"})
        );
    }

    #[test]
    fn collection_mixes_params_reject_limit_and_cursor_outside_the_contract() {
        for limit in [0, 101] {
            let error = collection_mixes_params(Some(limit), None).expect_err("limite");
            assert_eq!(error.code, "catalog_limit");
            assert!(!error.retryable);
        }
        let error = collection_mixes_params(None, Some(String::from("   "))).expect_err("cursor");
        assert_eq!(error.code, "catalog_invalid_cursor");
        assert!(!error.retryable);
        let longo = "c".repeat(talune_protocol::catalog_limits::MAX_CURSOR_LEN + 1);
        let error = collection_mixes_params(None, Some(longo)).expect_err("cursor longo");
        assert_eq!(error.code, "catalog_invalid_cursor");
    }

    #[test]
    fn collection_mixes_maps_mix_list_sections_in_wire_order() {
        let page = collection_mixes_of(&json!({
            "sections": [{
                "id": "mod-my-mixes",
                "kind": "mix_list",
                "title": "Seus mixes",
                "layout": "grid",
                "items": [{
                    "type": "playlist",
                    "id": "mix-0001",
                    "title": "Meu Mix 1",
                    "subtitle": "Artista Alfa, Artista Beta",
                    "image_id": "t:00112233445566778899aabbccddeeff",
                    "subtype": "mix"
                }],
                "next_cursor": "cur-mixes-2",
                "total": 2
            }],
            "audience": "user",
            "country": "BR",
            "locale": "pt-BR"
        }))
        .expect("mixes");
        assert_eq!(page.sections.len(), 1);
        let section = &page.sections[0];
        assert_eq!(section.kind, "mix_list");
        assert_eq!(section.items.len(), 1);
        assert_eq!(section.items[0].item_type, "playlist");
        assert_eq!(section.items[0].id, "mix-0001");
        assert_eq!(
            section.items[0].image_id.as_deref(),
            Some("t:00112233445566778899aabbccddeeff")
        );
        assert_eq!(section.next_cursor.as_deref(), Some("cur-mixes-2"));
        assert_eq!(section.total, Some(2));
        assert_eq!(page.audience.as_deref(), Some("user"));
    }

    #[test]
    fn collection_mixes_rejects_a_result_outside_the_contract() {
        assert!(collection_mixes_of(&json!({"sections": "x"})).is_err());
        assert!(collection_mixes_of(&json!({
            "sections": [{"id": "a", "kind": "mix_list", "title": 1, "items": []}]
        }))
        .is_err());
    }

    #[test]
    fn fake_collection_mixes_paginates_like_the_wire_fixture() {
        let primeira = fake_collection_mixes(None);
        assert_eq!(primeira.sections.len(), 1);
        assert_eq!(primeira.sections[0].kind, "mix_list");
        assert_eq!(primeira.sections[0].items[0].id, "mix-0001");
        assert_eq!(
            primeira.sections[0].next_cursor.as_deref(),
            Some("cur-mixes-2")
        );
        let segunda = fake_collection_mixes(Some("cur-mixes-2"));
        assert_eq!(segunda.sections[0].items[0].id, "mix-0002");
        assert!(segunda.sections[0].next_cursor.is_none());
    }

    #[test]
    fn collection_feed_params_send_limit_only_when_present() {
        assert_eq!(collection_feed_params(None).expect("params"), json!({}));
        assert_eq!(
            collection_feed_params(Some(50)).expect("params"),
            json!({"limit": 50})
        );
        for limit in [0, 101] {
            let error = collection_feed_params(Some(limit)).expect_err("limite");
            assert_eq!(error.code, "catalog_limit");
            assert!(!error.retryable);
        }
    }

    #[test]
    fn collection_feed_maps_entries_and_unseen_total_in_wire_order() {
        let page = collection_feed_of(&json!({
            "entries": [{
                "occurred_at": "2026-11-01",
                "seen": false,
                "item": {
                    "type": "album",
                    "id": "561498456",
                    "title": "Mad",
                    "subtitle": "Pip Millett",
                    "image_id": "alb/2001",
                    "subtype": "single",
                    "explicit": true,
                    "artist_id": "9028244"
                }
            }, {
                "occurred_at": "2026-10-01",
                "seen": true,
                "item": {
                    "type": "playlist",
                    "id": "mix-0001",
                    "title": "Meu Mix 1",
                    "image_id": "t:00112233445566778899aabbccddeeff",
                    "subtype": "mix"
                }
            }],
            "unseen_total": 1
        }))
        .expect("feed");
        assert_eq!(page.unseen_total, 1);
        assert_eq!(page.entries.len(), 2);
        assert_eq!(page.entries[0].occurred_at, "2026-11-01");
        assert!(!page.entries[0].seen);
        assert_eq!(page.entries[0].item.item_type, "album");
        assert_eq!(page.entries[0].item.id, "561498456");
        assert_eq!(page.entries[0].item.artist_id.as_deref(), Some("9028244"));
        assert_eq!(page.entries[1].item.item_type, "playlist");
        assert_eq!(
            page.entries[1].item.image_id.as_deref(),
            Some("t:00112233445566778899aabbccddeeff")
        );
    }

    #[test]
    fn collection_feed_rejects_a_result_outside_the_contract() {
        assert!(collection_feed_of(&json!({"entries": "x"})).is_err());
        assert!(collection_feed_of(&json!({
            "entries": [{"occurred_at": "2026-11-01", "seen": false, "item": {"title": "sem id"}}],
            "unseen_total": 0
        }))
        .is_err());
    }

    #[test]
    fn fake_collection_feed_matches_the_wire_fixture() {
        let feed = fake_collection_feed();
        assert_eq!(feed.unseen_total, 1);
        assert_eq!(feed.entries.len(), 2);
        assert_eq!(feed.entries[0].item.item_type, "album");
        assert!(!feed.entries[0].seen);
        assert_eq!(feed.entries[1].item.item_type, "playlist");
        assert!(feed.entries[1].seen);
    }

    #[test]
    fn catalog_detail_section_carries_total_from_the_wire() {
        let page = catalog_detail_of(&json!({
            "sections": [{
                "id": "albums",
                "kind": "albums",
                "title": "Álbuns",
                "items": [],
                "next_cursor": "cur-1",
                "total": 273
            }]
        }))
        .expect("page");

        assert_eq!(page.sections[0].total, Some(273));
        assert_eq!(page.sections[0].next_cursor.as_deref(), Some("cur-1"));
    }

    #[test]
    fn catalog_album_credits_of_mapeia_review_e_papeis() {
        let credits = catalog_album_credits_of(&json!({
            "review": {"source": "TiVo", "text": "Resenha curta."},
            "roles": [
                {"role": "Producer", "contributors": [
                    {"name": "Ana", "artist_id": "7"},
                    {"name": "Bia"}
                ]}
            ],
            "tracks": [{"track_id": 1, "roles": []}]
        }))
        .expect("créditos");

        let review = credits.review.expect("review");
        assert_eq!(review.source, "TiVo");
        assert_eq!(review.text, "Resenha curta.");
        assert_eq!(credits.roles.len(), 1);
        assert_eq!(credits.roles[0].role, "Producer");
        assert_eq!(
            credits.roles[0].contributors[0].artist_id.as_deref(),
            Some("7")
        );
        assert_eq!(credits.roles[0].contributors[1].artist_id, None);
    }

    #[test]
    fn catalog_album_credits_of_aceita_resenha_ausente_e_recusa_fora_do_contrato() {
        let credits =
            catalog_album_credits_of(&json!({"roles": [], "tracks": []})).expect("sem resenha");
        assert!(credits.review.is_none());
        assert!(credits.roles.is_empty());

        let error = catalog_album_credits_of(&json!({"roles": "x"})).expect_err("contrato");
        assert_eq!(error.code, "engine_protocol");
    }

    #[test]
    fn fake_catalog_album_credits_traz_review_e_papeis() {
        let credits = fake_catalog_album_credits();
        assert!(credits.review.is_some());
        assert!(!credits.roles.is_empty());
        assert!(credits
            .roles
            .iter()
            .any(|role| !role.contributors.is_empty()));
    }

    #[test]
    fn catalog_detail_item_carrega_a_descricao_do_contrato() {
        let page = catalog_detail_of(&json!({
            "item": {"type": "artist", "id": "7", "title": "Ada", "description": "Bio da Ada."},
            "sections": []
        }))
        .expect("page");

        assert_eq!(
            page.item.expect("item").description.as_deref(),
            Some("Bio da Ada.")
        );
    }

    #[test]
    fn fake_catalog_artist_traz_bio() {
        let page = fake_catalog_artist("fake-art-01").expect("artista");
        let item = page.item.expect("item");
        assert_eq!(item.item_type, "artist");
        assert!(item.description.is_some());
    }

    #[test]
    fn fake_catalog_more_ends_without_items() {
        let page = fake_catalog_more();

        assert!(page.sections.is_empty());
        assert!(page.item.is_none());
    }

    #[test]
    fn fake_catalog_home_mirrors_the_guest_fixture_shape() {
        let page = fake_catalog_home(None).expect("fake");

        assert_eq!(page.audience.as_deref(), Some("guest"));
        assert_eq!(page.sections.len(), 4);
        assert_eq!(page.sections[0].kind, "popular_artists");
        assert_eq!(
            page.sections[0].next_cursor.as_deref(),
            Some("fake-cur-popular-1")
        );
        assert_eq!(page.sections[1].kind, "featured_albums");
        assert_eq!(page.sections[2].kind, "featured_playlists");

        let travada = page.sections.last().expect("seção travada");
        assert!(travada.requires_session);
        assert!(travada.items.is_empty());

        for secao in &page.sections {
            for item in &secao.items {
                assert!(
                    item.id.starts_with("fake-"),
                    "id fictício marcado: {}",
                    item.id
                );
            }
        }
    }

    #[test]
    fn fake_catalog_home_serves_editorial_and_refuses_uploads() {
        let editorial = fake_catalog_home(Some("editorial")).expect("editorial");
        let recent = editorial
            .sections
            .iter()
            .find(|section| section.kind == "recently_played")
            .expect("recente");
        assert_eq!(recent.layout.as_deref(), Some("compact"));
        assert!(editorial
            .sections
            .iter()
            .any(|section| section.next_cursor.is_some()));

        for feed in ["uploads", "future"] {
            let error = fake_catalog_home(Some(feed)).expect_err(feed);
            assert_eq!(error.code, "invalid_request");
            assert!(!error.retryable);
        }
        assert!(fake_catalog_home(Some("  ")).is_ok());
    }

    #[test]
    fn catalog_home_maps_the_editorial_fixture() {
        let page = catalog_home_of(&fixture_result(include_str!(
            "../tests/fixtures/responses/catalog.home.editorial.json"
        )))
        .expect("editorial");

        let recent = page
            .sections
            .iter()
            .find(|section| section.kind == "recently_played")
            .expect("recente");
        assert_eq!(recent.layout.as_deref(), Some("compact"));
        assert_eq!(recent.items.len(), 2);

        let picks = page
            .sections
            .iter()
            .find(|section| section.id == "staff_picks.albums")
            .expect("editorial");
        assert_eq!(picks.next_cursor.as_deref(), Some("cur-staff-1"));
    }

    #[test]
    fn status_maps_output_mode_device_and_fallback() {
        let status = queue_status_of(&json!({
            "status": "Playing",
            "track_id": 7,
            "position_ms": 1000,
            "duration_ms": 200000,
            "mode": "shared",
            "device_id": "fones-usb",
            "fallback": {
                "requested_mode": "exclusive",
                "mode": "shared",
                "code": "device_busy"
            }
        }))
        .expect("status");

        assert_eq!(status.mode.as_deref(), Some("shared"));
        assert_eq!(status.device_id.as_deref(), Some("fones-usb"));
        let fallback = status.fallback.expect("fallback");
        assert_eq!(fallback.requested_mode, "exclusive");
        assert_eq!(fallback.mode, "shared");
        assert_eq!(fallback.code, "device_busy");
    }

    #[test]
    fn library_recents_maps_to_the_tauri_event_with_the_wire_payload() {
        let (event, payload) =
            library_event(talune_protocol::events::LIBRARY_RECENTS_CHANGED, &json!({}))
                .expect("recents");

        assert_eq!(event, "talune://library-recents-changed");
        assert_eq!(payload, json!({}));
        let (history, history_payload) =
            library_event(talune_protocol::events::LIBRARY_HISTORY_CHANGED, &json!({}))
                .expect("history");
        assert_eq!(history, "talune://library-history-changed");
        assert_eq!(history_payload, json!({}));
        assert!(library_event(talune_protocol::events::TRACK_STARTED, &json!({})).is_none());
        assert!(library_event(talune_protocol::events::QUEUE_CHANGED, &json!({})).is_none());
    }

    #[test]
    fn only_play_events_are_observed_for_recents() {
        assert!(observes_play(talune_protocol::events::TRACK_STARTED));
        assert!(observes_play(talune_protocol::events::TRACK_ENDED));
        assert!(!observes_play(talune_protocol::events::POSITION));
        assert!(!observes_play(talune_protocol::events::PLAYBACK_STATE));
        assert!(!observes_play(
            talune_protocol::events::LIBRARY_RECENTS_CHANGED
        ));
    }

    #[test]
    fn output_fallback_event_updates_mode_and_fallback() {
        let base = queue_status_of(&json!({
            "status": "Playing",
            "track_id": 7,
            "position_ms": 1000,
            "duration_ms": 200000,
            "mode": "exclusive"
        }))
        .expect("base");

        let next = apply_event(
            &base,
            talune_protocol::events::OUTPUT_FALLBACK,
            &json!({
                "requested_mode": "exclusive",
                "mode": "shared",
                "code": "format_unsupported",
                "message": "formato recusado"
            }),
        )
        .expect("fallback");

        assert_eq!(next.mode.as_deref(), Some("shared"));
        let fallback = next.fallback.expect("fallback");
        assert_eq!(fallback.code, "format_unsupported");
    }

    #[test]
    fn device_recovered_event_updates_device_without_error() {
        let base = queue_status_of(&json!({
            "status": "Playing",
            "track_id": 7,
            "position_ms": 1000,
            "duration_ms": 200000,
            "device_id": "fones",
            "mode": "shared"
        }))
        .expect("base");

        let next = apply_event(
            &base,
            talune_protocol::events::DEVICE_RECOVERED,
            &json!({"device_id": "caixa", "mode": "shared"}),
        )
        .expect("recovered");

        assert_eq!(next.device_id.as_deref(), Some("caixa"));
        assert_eq!(next.mode.as_deref(), Some("shared"));
        assert!(next.error.is_none());
        assert!(next.is_playing);
    }

    #[test]
    fn device_lost_event_keeps_playing_without_error() {
        let base = queue_status_of(&json!({
            "status": "Playing",
            "track_id": 7,
            "position_ms": 1000,
            "duration_ms": 200000,
            "device_id": "fones"
        }))
        .expect("base");

        let next = apply_event(
            &base,
            talune_protocol::events::DEVICE_LOST,
            &json!({"device_id": "fones"}),
        )
        .expect("lost");

        assert_eq!(next.device_id.as_deref(), Some("fones"));
        assert!(next.error.is_none());
        assert!(next.is_playing);
    }

    #[test]
    fn playback_state_patches_playing_and_buffering() {
        let base = queue_status_of(&json!({
            "status": "Paused",
            "track_id": 7,
            "position_ms": 1000,
            "duration_ms": 200000,
            "volume": 0.5,
            "muted": false,
            "quality_requested": "LOSSLESS",
            "volume_locked": false,
            "volume_lock_reason": null
        }))
        .expect("base");
        assert_eq!(base.muted, Some(false));
        assert_eq!(base.quality_requested.as_deref(), Some("LOSSLESS"));

        let next = apply_playback_state(
            &base,
            &json!({
                "status": "Playing",
                "position_ms": 1500,
                "buffering": true,
                "repeat": "All",
                "source": {"kind": "album", "title": "Maré"},
                "volume": 0.8,
                "muted": true
            }),
        );
        assert!(next.is_playing);
        assert_eq!(next.position_ms, 1500);
        assert_eq!(next.track_id, "7");
        assert_eq!(next.buffering, Some(true));
        assert_eq!(next.repeat.as_deref(), Some("All"));
        let source = next.source.as_ref().expect("source");
        assert_eq!(source.kind, "album");
        assert_eq!(source.title, "Maré");
        assert_eq!(next.volume, Some(0.8));
        assert_eq!(next.muted, Some(true));
        assert_eq!(next.quality_requested.as_deref(), Some("LOSSLESS"));
    }

    #[test]
    fn position_event_only_moves_pointer() {
        let base = queue_status_of(&json!({
            "status": "Playing",
            "track_id": 7,
            "position_ms": 1000,
            "duration_ms": 200000
        }))
        .expect("base");
        let next = apply_position(&base, &json!({"position_ms": 2500, "duration_ms": 200000}));
        assert_eq!(next.position_ms, 2500);
        assert_eq!(next.track_id, "7");
        assert!(next.is_playing);
    }

    #[test]
    fn track_started_resets_pointer_and_keeps_volume() {
        let base = queue_status_of(&json!({
            "status": "Playing",
            "track_id": 7,
            "position_ms": 9000,
            "duration_ms": 200000,
            "volume": 0.5,
            "quality_label": "LOSSLESS"
        }))
        .expect("base");
        let next = apply_track_started(
            &base,
            &json!({
                "track_id": 14234195,
                "duration_ms": 183000,
                "quality_label": "16-BIT 44.1KHZ",
                "quality_tier": "lossless"
            }),
        );
        assert_eq!(next.track_id, "14234195");
        assert_eq!(next.position_ms, 0);
        assert_eq!(next.duration_ms, 183000);
        assert!(next.is_playing);
        assert_eq!(next.volume, Some(0.5));
        assert_eq!(next.quality_label.as_deref(), Some("16-BIT 44.1KHZ"));
        assert_eq!(next.quality_tier.as_deref(), Some("lossless"));
        assert!(next.error.is_none());
    }

    #[test]
    fn apply_event_routes_by_method_and_ignores_unknown() {
        let base = queue_status_of(&json!({
            "status": "Playing",
            "track_id": 7,
            "position_ms": 1000,
            "duration_ms": 200000
        }))
        .expect("base");
        let state = apply_event(
            &base,
            talune_protocol::events::PLAYBACK_STATE,
            &json!({"status": "Paused"}),
        )
        .expect("state");
        assert!(!state.is_playing);
        let position = apply_event(
            &base,
            talune_protocol::events::POSITION,
            &json!({"position_ms": 2500}),
        )
        .expect("position");
        assert_eq!(position.position_ms, 2500);
        let ended = apply_event(
            &base,
            talune_protocol::events::TRACK_ENDED,
            &json!({"track_id": 7, "completed": true}),
        )
        .expect("ended");
        assert!(!ended.is_playing);
        assert!(apply_event(&base, "queue.changed", &json!({})).is_none());
    }

    #[test]
    fn suggest_params_exigem_termo_e_faixa_de_limite() {
        let params = catalog_suggest_params(String::from("  maré  "), None).expect("params");
        assert_eq!(params.get("query").and_then(Value::as_str), Some("maré"));
        assert_eq!(
            params.get("limit").and_then(Value::as_u64),
            Some(u64::from(talune_protocol::search_limits::DEFAULT))
        );

        let params = catalog_suggest_params(String::from("maré"), Some(7)).expect("params");
        assert_eq!(params.get("limit").and_then(Value::as_u64), Some(7));

        for errado in [
            catalog_suggest_params(String::new(), None),
            catalog_suggest_params(String::from("   "), None),
            catalog_suggest_params(String::from("maré"), Some(0)),
            catalog_suggest_params(String::from("maré"), Some(101)),
        ] {
            let erro = errado.expect_err("suggest inválido");
            assert!(!erro.retryable);
        }
    }

    #[test]
    fn suggest_of_mapeia_a_lista_do_dispatch_e_pula_entradas_sem_id_ou_titulo() {
        let sugestoes = catalog_suggest_of(&json!([
            {"kind": "Artist", "id": "art-1", "title": "Íris Cobalto", "subtitle": "Artista"},
            {"kind": "TRACK", "id": "trk-9", "title": "Maré", "subtitle": "Íris"},
            {"kind": "Artist", "id": "", "title": "Sem id", "subtitle": ""},
            {"kind": "Album", "id": "alb-2", "title": "", "subtitle": ""},
            {"id": "x", "title": "Sem kind", "subtitle": ""},
        ]));

        assert_eq!(sugestoes.len(), 2);
        assert_eq!(sugestoes[0].kind, "artist");
        assert_eq!(sugestoes[0].id, "art-1");
        assert_eq!(sugestoes[0].title, "Íris Cobalto");
        assert_eq!(sugestoes[1].kind, "track");
        assert_eq!(sugestoes[1].id, "trk-9");
        assert!(catalog_suggest_of(&Value::Null).is_empty());
    }

    #[test]
    fn fake_suggest_filtra_pelo_termo_e_respeita_o_limite() {
        let todas = fake_catalog_suggest("", 10);
        assert!(!todas.is_empty());

        let filtradas = fake_catalog_suggest("maré", 10);
        assert!(!filtradas.is_empty());
        assert!(filtradas.iter().all(|sugestao| {
            format!("{} {}", sugestao.title, sugestao.subtitle)
                .to_lowercase()
                .contains("maré")
        }));

        let limitadas = fake_catalog_suggest("", 1);
        assert_eq!(limitadas.len(), 1);
        assert!(fake_catalog_suggest("zzz-sem-nada", 10).is_empty());
    }

    #[test]
    fn downloads_remove_params_rejeitam_id_invalido() {
        let params = downloads_remove_params(42).expect("params");
        assert_eq!(params.get("track_id").and_then(Value::as_i64), Some(42));

        for errado in [downloads_remove_params(0), downloads_remove_params(-7)] {
            assert_eq!(errado.expect_err("id inválido").code, "invalid_request");
        }
    }

    #[test]
    fn downloads_remove_of_mapeia_track_id_e_removed() {
        let resultado =
            downloads_remove_of(&json!({"track_id": 42, "removed": true})).expect("remove");
        assert_eq!(resultado.track_id, 42);
        assert!(resultado.removed);

        assert_eq!(
            downloads_remove_of(&json!({"track_id": 42}))
                .expect_err("sem removed")
                .code,
            "engine_protocol"
        );
    }

    #[test]
    fn somar_cache_soma_arquivos_e_ignora_diretorio_ausente() {
        let base = std::env::temp_dir().join(format!("talune-cache-teste-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("capas")).expect("pastas");
        std::fs::write(base.join("a.bin"), [0u8; 100]).expect("a");
        std::fs::write(base.join("capas").join("b.bin"), [0u8; 56]).expect("b");

        let tamanho = somar_cache(&base);
        assert_eq!(tamanho.bytes, 156);
        assert_eq!(tamanho.arquivos, 2);

        let ausente = somar_cache(&base.join("nao-existe"));
        assert_eq!(ausente.bytes, 0);
        assert_eq!(ausente.arquivos, 0);

        let _ = std::fs::remove_dir_all(&base);
    }

    #[cfg(windows)]
    #[tokio::test]
    #[ignore]
    async fn live_engine_resolves_a_track_without_error() {
        let before = request("status", json!({})).await.expect("status inicial");
        let volume = before.get("volume").and_then(Value::as_f64).unwrap_or(1.0);
        request("volume.set", json!({"volume": 0.0, "force": true}))
            .await
            .expect("silenciar");
        request("play", json!({"tracks": [14234195], "quality": "LOSSLESS"}))
            .await
            .expect("play resolve sem erro");
        tokio::time::sleep(Duration::from_secs(3)).await;
        let after = request("status", json!({})).await.expect("status final");
        assert!(after.get("error").and_then(Value::as_str).is_none());
        assert!(after.get("position_ms").and_then(Value::as_u64).is_some());
        let _ = request("stop", json!({})).await;
        let _ = request("volume.set", json!({"volume": volume, "force": true})).await;
    }
}
