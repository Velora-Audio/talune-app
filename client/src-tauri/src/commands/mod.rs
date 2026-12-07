use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use talune_protocol::{content_settings, cover_settings, methods, payloads, scrobble_settings};
use tauri::{
    AppHandle, Emitter, Manager, Runtime, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};
use tauri_plugin_clipboard_manager::ClipboardExt;
use url::Url;

use super::accent::AccentPublicado;
use super::engine::{self, EngineError};
use super::janela;

const JANELA_AUTH: &str = "talune-auth";
const JANELA_AUTH_TITULO: &str = "Entrar com TIDAL";
const JANELA_AUTH_LARGURA: f64 = 480.0;
const JANELA_AUTH_ALTURA: f64 = 640.0;
const POLL_AUTH: Duration = Duration::from_millis(900);
const PRAZO_AUTORIZACAO_MIN: u64 = 60;
const PRAZO_AUTORIZACAO_MAX: u64 = 3600;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct QualityOptionDto {
    pub id: String,
    pub tier: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ClientInfo {
    pub version: &'static str,
    pub plataforma: &'static str,
    pub material: Option<&'static str>,
    pub trace: bool,
    pub qualities: Vec<QualityOptionDto>,
    pub repeat_modes: Vec<String>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality_tier: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explicit: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artist_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub album_id: Option<String>,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct CatalogResults {
    pub tracks: Vec<TrackSummary>,
    pub albums: Vec<CatalogDetailItem>,
    pub artists: Vec<CatalogDetailItem>,
    pub playlists: Vec<CatalogDetailItem>,
    pub top: Option<CatalogDetailItem>,
    pub images: Option<CatalogImageTemplate>,
    pub total_tracks: u64,
    pub total_albums: u64,
    pub total_artists: u64,
    pub total_playlists: u64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LibraryItem {
    #[serde(rename = "type")]
    pub item_type: String,
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub image_id: Option<String>,
    pub duration_ms: Option<u64>,
    pub explicit: Option<bool>,
    pub quality: Option<String>,
    pub quality_tier: Option<String>,
    pub release_date: Option<String>,
    pub item_count: Option<u32>,
    pub track_number: Option<u32>,
    pub volume_number: Option<u32>,
    pub artist_id: Option<String>,
    pub album_id: Option<String>,
    pub description: Option<String>,
    pub video_cover_id: Option<String>,
    pub saved: Option<bool>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySaveResult {
    pub kind: String,
    pub id: String,
    pub saved: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CatalogSuggestion {
    pub kind: String,
    pub id: String,
    pub title: String,
    pub subtitle: String,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DownloadsRemoveResult {
    pub track_id: i64,
    pub removed: bool,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CacheTamanho {
    pub bytes: u64,
    pub arquivos: u64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LibraryPage {
    pub items: Vec<LibraryItem>,
    pub total: u64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LibraryHistoryEntry {
    pub play_id: u64,
    pub track_id: String,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub album_id: Option<String>,
    pub image_id: Option<String>,
    pub duration_ms: Option<u64>,
    pub played_at: u64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LibraryHistoryPage {
    pub items: Vec<LibraryHistoryEntry>,
    pub next_cursor: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LibraryRecentAlbumEntry {
    pub album: LibraryItem,
    pub album_saved: bool,
    pub added_at: u64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tracks: Vec<LibraryItem>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LibraryRecentAlbumsPage {
    pub items: Vec<LibraryRecentAlbumEntry>,
    pub total: u64,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryStats {
    pub tracks: u64,
    pub albums: u64,
    pub artists: u64,
    pub playlists: u64,
    pub downloads: u64,
    pub history: u64,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryRecentEntry {
    pub kind: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub item_type: Option<String>,
    pub item_id: Option<String>,
    pub image_id: Option<String>,
    pub play_count: u32,
    pub last_played_at: u64,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryRecentDay {
    pub date: String,
    pub entries: Vec<LibraryRecentEntry>,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySync {
    pub tracks: u64,
    pub albums: u64,
    pub artists: u64,
    pub playlists: u64,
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
    pub quality_tier: Option<String>,
    pub artist_id: Option<String>,
    pub album_id: Option<String>,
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
    pub quality_tier: Option<String>,
    pub duration_ms: Option<u64>,
    pub track_number: Option<u32>,
    pub volume_number: Option<u32>,
    pub release_date: Option<String>,
    pub item_count: Option<u32>,
    pub explicit: Option<bool>,
    pub available: Option<bool>,
    pub artist_id: Option<String>,
    pub album_id: Option<String>,
    pub video_cover_id: Option<String>,
    pub description: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CatalogAlbumReview {
    pub source: String,
    pub text: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CatalogCreditContributor {
    pub name: String,
    pub artist_id: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CatalogCreditRole {
    pub role: String,
    pub contributors: Vec<CatalogCreditContributor>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CatalogAlbumCredits {
    pub review: Option<CatalogAlbumReview>,
    pub roles: Vec<CatalogCreditRole>,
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
    pub total: Option<u64>,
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
pub struct CollectionFeedEntry {
    pub occurred_at: String,
    pub seen: bool,
    pub item: CatalogDetailItem,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CollectionFeedPage {
    pub entries: Vec<CollectionFeedEntry>,
    pub unseen_total: u32,
    pub images: Option<CatalogImageTemplate>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ContaInfo {
    pub user_id: i64,
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub country: String,
    pub subscription_tier: Option<String>,
    pub subscription_status: Option<String>,
    pub valid_until: Option<String>,
    pub highest_quality: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LetraLinha {
    pub at_ms: Option<u32>,
    pub text: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LetraPagina {
    pub track_id: i64,
    pub text: String,
    pub lines: Vec<LetraLinha>,
    pub synced: bool,
    pub instrumental: bool,
    pub provider: Option<String>,
    pub rtl: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct QueueScopeDto {
    pub kind: String,
    #[serde(default)]
    pub seed: Option<u32>,
    #[serde(default)]
    pub container: Option<i64>,
}

impl QueueScopeDto {
    fn para_wire(&self) -> serde_json::Value {
        let mut params = serde_json::Map::new();
        params.insert("kind".to_owned(), json!(self.kind));
        if let Some(seed) = self.seed {
            params.insert("seed".to_owned(), json!(seed));
        }
        if let Some(container) = self.container {
            params.insert("container".to_owned(), json!(container));
        }
        serde_json::Value::Object(params)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct QueueSourceDto {
    pub kind: String,
    pub title: String,
    #[serde(default)]
    pub item_type: Option<String>,
    #[serde(default)]
    pub item_id: Option<String>,
}

impl QueueSourceDto {
    fn para_wire(&self) -> payloads::QueueSource {
        payloads::QueueSource {
            kind: self.kind.clone(),
            title: self.title.clone(),
            item_type: self.item_type.clone(),
            item_id: self.item_id.clone(),
        }
    }
}

#[derive(Serialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FallbackStatus {
    pub requested_mode: String,
    pub mode: String,
    pub code: String,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct QueueStatus {
    pub track_id: String,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub is_playing: bool,
    pub volume: Option<f64>,
    pub volume_forced: Option<bool>,
    pub muted: Option<bool>,
    pub quality_requested: Option<String>,
    pub volume_locked: Option<bool>,
    pub volume_lock_reason: Option<String>,
    pub repeat: Option<String>,
    pub quality_label: Option<String>,
    pub quality_tier: Option<String>,
    pub mode: Option<String>,
    pub device_id: Option<String>,
    pub fallback: Option<FallbackStatus>,
    pub source: Option<QueueSourceDto>,
    pub error: Option<String>,
    pub buffering: Option<bool>,
    pub saved: Option<bool>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TrackArtistDto {
    pub id: String,
    pub name: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TrackRef {
    pub track_id: String,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub artist_id: Option<String>,
    pub album_id: Option<String>,
    pub artists: Vec<TrackArtistDto>,
    pub image_id: Option<String>,
    pub images: Option<CatalogImageTemplate>,
    pub duration_ms: Option<u64>,
    pub qualities: Vec<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct QueueView {
    pub track_ids: Vec<String>,
    pub index: usize,
    pub shuffled: Option<bool>,
    pub source: Option<QueueSourceDto>,
    pub source_title: Option<String>,
    pub source_kind: Option<String>,
    pub source_item_type: Option<String>,
    pub source_item_id: Option<String>,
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
    muted: bool,
    crossfade_ms: u32,
    blocked_artists: Vec<String>,
    sem_faixa: bool,
    shuffled: bool,
    quality_label: Option<String>,
    quality_tier: Option<String>,
    repeat: Option<String>,
    exclusive: bool,
    device_id: Option<String>,
    source: Option<QueueSourceDto>,
}

impl Default for FakePlayer {
    fn default() -> Self {
        Self {
            index: 0,
            is_playing: false,
            position_ms: 0,
            volume: 1.0,
            volume_forced: false,
            muted: false,
            crossfade_ms: 0,
            sem_faixa: false,
            shuffled: false,
            quality_label: None,
            quality_tier: None,
            repeat: None,
            exclusive: false,
            device_id: Some(String::from("fake-device")),
            source: None,
            blocked_artists: Vec::new(),
        }
    }
}

impl FakePlayer {
    pub fn em_reproducao(&self) -> bool {
        self.is_playing
    }
}

fn fake_catalog() -> Vec<TrackSummary> {
    vec![
        TrackSummary {
            track_id: String::from("fake-track-01"),
            title: String::from("Fake Primeira Faixa"),
            artist_name: String::from("Talune Fake"),
            duration_ms: 183_000,
            image_id: Some(String::from("alb/fake-01")),
            quality: Some(String::from("LOSSLESS")),
            quality_tier: None,
            explicit: Some(false),
            artist_id: Some(String::from("fake-art-01")),
            album_id: Some(String::from("fake-alb-01")),
        },
        TrackSummary {
            track_id: String::from("fake-track-02"),
            title: String::from("Fake Segunda Faixa"),
            artist_name: String::from("Talune Fake"),
            duration_ms: 214_000,
            image_id: Some(String::from("alb/fake-02")),
            quality: Some(String::from("HI_RES_LOSSLESS")),
            quality_tier: None,
            explicit: Some(false),
            artist_id: Some(String::from("fake-art-01")),
            album_id: Some(String::from("fake-alb-02")),
        },
        TrackSummary {
            track_id: String::from("fake-track-03"),
            title: String::from("Fake Terceira Faixa"),
            artist_name: String::from("Talune Fake"),
            duration_ms: 197_000,
            image_id: Some(String::from("alb/fake-03")),
            quality: Some(String::from("LOSSLESS")),
            quality_tier: None,
            explicit: Some(false),
            artist_id: Some(String::from("fake-art-01")),
            album_id: Some(String::from("fake-alb-03")),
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
        muted: Some(player.muted),
        quality_requested: Some("LOSSLESS".to_string()),
        volume_locked: Some(player.volume_forced),
        volume_lock_reason: if player.volume_forced {
            Some("forced".to_string())
        } else {
            None
        },
        repeat: player.repeat.clone(),
        quality_label: player.quality_label.clone(),
        quality_tier: player.quality_tier.clone(),
        mode: Some(if player.exclusive {
            String::from("exclusive")
        } else {
            String::from("shared")
        }),
        device_id: player.device_id.clone(),
        fallback: None,
        source: player.source.clone(),
        error: None,
        buffering: None,
        saved: None,
    }
}

fn fake_track_ref(track_id: &str) -> TrackRef {
    let images = Some(CatalogImageTemplate {
        url: String::from("https://images.example/images/{id}/{size}x{size}.jpg"),
        sizes: vec![80, 160, 320, 640, 1280],
    });
    let (title, artist, album, image_id) = match track_id {
        "fake-trk-01" => (
            Some("Fio de Luz".to_string()),
            Some("Íris Cobalto".to_string()),
            Some("Maré de Vidro".to_string()),
            Some("alb/fake-01".to_string()),
        ),
        "fake-trk-02" => (
            Some("Maré de Vidro".to_string()),
            Some("Íris Cobalto".to_string()),
            Some("Maré de Vidro".to_string()),
            Some("alb/fake-01".to_string()),
        ),
        "fake-trk-03" => (
            Some("Cobalto".to_string()),
            Some("Íris Cobalto".to_string()),
            Some("Maré de Vidro".to_string()),
            Some("alb/fake-01".to_string()),
        ),
        "fake-trk-04" => (
            Some("Neblina".to_string()),
            Some("Íris Cobalto".to_string()),
            Some("Cidade Submersa".to_string()),
            Some("alb/fake-02".to_string()),
        ),
        "fake-trk-05" => (
            Some("Horizonte".to_string()),
            Some("Íris Cobalto".to_string()),
            Some("Poeira Fina".to_string()),
            Some("alb/fake-03".to_string()),
        ),
        "fake-track-01" => (
            Some("Fake Primeira Faixa".to_string()),
            Some("Talune Fake".to_string()),
            Some("Fake Álbum Um".to_string()),
            Some("alb/fake-01".to_string()),
        ),
        "fake-track-02" => (
            Some("Fake Segunda Faixa".to_string()),
            Some("Talune Fake".to_string()),
            Some("Fake Álbum Dois".to_string()),
            Some("alb/fake-02".to_string()),
        ),
        "fake-track-03" => (
            Some("Fake Terceira Faixa".to_string()),
            Some("Talune Fake".to_string()),
            Some("Fake Álbum Três".to_string()),
            Some("alb/fake-03".to_string()),
        ),
        other => {
            let track = fake_catalog()
                .into_iter()
                .find(|track| track.track_id == other);
            (
                track
                    .as_ref()
                    .map(|track| track.title.clone())
                    .or_else(|| Some(format!("Faixa {other}"))),
                track
                    .map(|track| track.artist_name)
                    .or_else(|| Some("Íris Cobalto".to_string())),
                Some("Maré de Vidro".to_string()),
                Some("alb/fake-01".to_string()),
            )
        }
    };
    let (album_id, qualities) = match track_id {
        "fake-trk-04" | "fake-track-02" => (
            Some("fake-alb-02".to_string()),
            vec![
                "LOW".to_string(),
                "HIGH".to_string(),
                "LOSSLESS".to_string(),
                "HI_RES_LOSSLESS".to_string(),
            ],
        ),
        "fake-trk-05" | "fake-track-03" => (
            Some("fake-alb-03".to_string()),
            vec![
                "LOW".to_string(),
                "HIGH".to_string(),
                "LOSSLESS".to_string(),
                "HI_RES_LOSSLESS".to_string(),
            ],
        ),
        _ => (
            Some("fake-alb-01".to_string()),
            vec![
                "LOW".to_string(),
                "HIGH".to_string(),
                "LOSSLESS".to_string(),
            ],
        ),
    };
    TrackRef {
        track_id: track_id.to_owned(),
        title,
        artist,
        album,
        artist_id: Some("fake-art-01".to_string()),
        album_id,
        artists: Vec::new(),
        image_id,
        images,
        duration_ms: fake_catalog()
            .into_iter()
            .find(|track| track.track_id == track_id)
            .map(|track| track.duration_ms),
        qualities,
    }
}

fn fake_view(player: &FakePlayer) -> QueueView {
    let source = player.source.clone();
    QueueView {
        track_ids: fake_catalog()
            .into_iter()
            .map(|track| track.track_id)
            .collect(),
        index: player.index,
        shuffled: Some(player.shuffled),
        source: source.clone(),
        source_title: source.as_ref().map(|origem| origem.title.clone()),
        source_kind: source.as_ref().map(|origem| origem.kind.clone()),
        source_item_type: source.as_ref().and_then(|origem| origem.item_type.clone()),
        source_item_id: source.as_ref().and_then(|origem| origem.item_id.clone()),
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
        .parse::<i64>()
        .map_err(|_| EngineError::new("invalid_request", "track_id inválido", false))
}

fn montar_info(
    plataforma: &'static str,
    material: Option<&'static str>,
    trace: bool,
) -> ClientInfo {
    let qualities = talune_protocol::Hello::default_qualities()
        .into_iter()
        .map(|q| QualityOptionDto {
            id: q.id,
            tier: q.tier,
        })
        .collect();
    let repeat_modes = talune_protocol::Hello::default_repeat_modes();
    ClientInfo {
        version: env!("CARGO_PKG_VERSION"),
        plataforma,
        material,
        trace,
        qualities,
        repeat_modes,
    }
}

#[tauri::command]
pub fn client_info(material: State<MaterialAplicado>) -> ClientInfo {
    let aplicado = material.0.lock().unwrap_or_else(|erro| erro.into_inner());
    montar_info(std::env::consts::OS, *aplicado, crate::trace::enabled())
}

#[tauri::command]
pub fn accent_sistema(publicado: State<Mutex<AccentPublicado>>) -> Option<String> {
    let estado = publicado.lock().unwrap_or_else(|erro| erro.into_inner());
    estado.valor()
}

#[tauri::command]
pub fn trace_ui(kind: String, detail: Option<serde_json::Value>) {
    crate::trace::ui_event(&kind, detail.as_ref());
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

fn comando_abrir_navegador(url: &str) -> (String, Vec<String>) {
    #[cfg(windows)]
    {
        (
            String::from("cmd"),
            vec![
                String::from("/C"),
                String::from("start"),
                String::new(),
                url.to_owned(),
            ],
        )
    }
    #[cfg(target_os = "macos")]
    {
        (String::from("open"), vec![url.to_owned()])
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        (String::from("xdg-open"), vec![url.to_owned()])
    }
}

#[tauri::command]
pub fn auth_abrir_navegador(verification_uri: String) -> Result<(), EngineError> {
    if !verification_uri_valida(&verification_uri) {
        return Err(EngineError::new(
            "invalid_request",
            "endereço de autorização inválido",
            false,
        ));
    }
    let (programa, args) = comando_abrir_navegador(&verification_uri);
    std::process::Command::new(programa)
        .args(args)
        .spawn()
        .map(|_| ())
        .map_err(|_| {
            EngineError::new(
                "browser_unavailable",
                "não foi possível abrir o navegador",
                true,
            )
        })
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
pub async fn catalog_search(
    query: String,
    scope: Option<String>,
    types: Option<Vec<String>>,
) -> Result<CatalogResults, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::fake_catalog_search(
            &query,
            scope.as_deref(),
            types.as_deref(),
        ));
    }
    let mut params = json!({"query": query, "limit": 20});
    if let Some(obj) = params.as_object_mut() {
        if let Some(scope) = scope.as_deref().filter(|value| !value.is_empty()) {
            obj.insert(String::from("scope"), json!(scope));
        }
        if let Some(types) = types.filter(|list| !list.is_empty()) {
            obj.insert(String::from("types"), json!(types));
        }
    }
    let results = engine::request("search", params).await?;
    Ok(engine::catalog_of(&results))
}

fn library_query_params(
    kind: String,
    limit: Option<u32>,
    offset: Option<u32>,
    sort: Option<String>,
) -> Result<serde_json::Value, EngineError> {
    let kind = kind.trim();
    if kind.is_empty() {
        return Err(EngineError::new(
            "invalid_request",
            "kind é obrigatório",
            false,
        ));
    }
    let mut params = serde_json::Map::new();
    params.insert(String::from("kind"), json!(kind));
    if let Some(limit) = limit {
        params.insert(String::from("limit"), json!(limit));
    }
    if let Some(offset) = offset {
        params.insert(String::from("offset"), json!(offset));
    }
    if let Some(sort) = sort
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
    {
        params.insert(String::from("sort"), json!(sort));
    }
    Ok(serde_json::Value::Object(params))
}

fn library_sync_params(mode: Option<String>) -> serde_json::Value {
    let mode = mode
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| String::from("full"));
    json!({ "mode": mode })
}

#[tauri::command]
pub async fn library_query(
    kind: String,
    limit: Option<u32>,
    offset: Option<u32>,
    sort: Option<String>,
) -> Result<LibraryPage, EngineError> {
    let params = library_query_params(kind, limit, offset, sort)?;
    if engine::fake_enabled() {
        let kind = params
            .get("kind")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        let limit = params
            .get("limit")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(u64::from(talune_protocol::library_limits::DEFAULT))
            as u32;
        let offset = params
            .get("offset")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0) as u32;
        return Ok(engine::fake_library_page(kind, limit, offset));
    }
    let page = engine::request("library.query", params).await?;
    engine::library_page_of(&page)
}

#[tauri::command]
pub async fn library_history(
    limit: Option<u32>,
    cursor: Option<String>,
) -> Result<LibraryHistoryPage, EngineError> {
    if engine::fake_enabled() {
        return Ok(LibraryHistoryPage {
            items: Vec::new(),
            next_cursor: None,
        });
    }
    let mut params = serde_json::Map::new();
    if let Some(limit) = limit {
        params.insert(String::from("limit"), json!(limit));
    }
    if let Some(cursor) = cursor {
        params.insert(String::from("cursor"), json!(cursor));
    }
    let page = engine::request("library.history", serde_json::Value::Object(params)).await?;
    engine::library_history_of(&page)
}

#[tauri::command]
pub async fn library_recent_albums(
    limit: Option<u32>,
    offset: Option<u32>,
) -> Result<LibraryRecentAlbumsPage, EngineError> {
    if engine::fake_enabled() {
        return Ok(LibraryRecentAlbumsPage {
            items: Vec::new(),
            total: 0,
        });
    }
    let mut params = serde_json::Map::new();
    if let Some(limit) = limit {
        params.insert(String::from("limit"), json!(limit));
    }
    if let Some(offset) = offset {
        params.insert(String::from("offset"), json!(offset));
    }
    let page = engine::request("library.recentAlbums", serde_json::Value::Object(params)).await?;
    engine::library_recent_albums_of(&page)
}

#[tauri::command]
pub async fn library_recents(
    day_limit: Option<u32>,
    entry_limit: Option<u32>,
) -> Result<Vec<LibraryRecentDay>, EngineError> {
    if engine::fake_enabled() {
        return Ok(Vec::new());
    }
    let mut params = serde_json::Map::new();
    if let Some(day_limit) = day_limit {
        params.insert(String::from("day_limit"), json!(day_limit));
    }
    if let Some(entry_limit) = entry_limit {
        params.insert(String::from("entry_limit"), json!(entry_limit));
    }
    let days = engine::request("library.recents", serde_json::Value::Object(params)).await?;
    engine::library_recents_of(&days)
}

#[tauri::command]
pub async fn library_stats() -> Result<LibraryStats, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::fake_library_stats());
    }
    let stats = engine::request("library.stats", json!({})).await?;
    Ok(engine::library_stats_of(&stats))
}

fn library_write_params(kind: String, id: String) -> Result<serde_json::Value, EngineError> {
    let kind = kind.trim();
    let id = id.trim();
    if kind.is_empty() || id.is_empty() {
        return Err(EngineError::new(
            "invalid_request",
            "kind e id são obrigatórios",
            false,
        ));
    }
    Ok(json!({"kind": kind, "id": id}))
}

async fn library_write(
    method: &str,
    kind: String,
    id: String,
) -> Result<LibrarySaveResult, EngineError> {
    let params = library_write_params(kind, id)?;
    if engine::fake_enabled() {
        let kind = params["kind"].as_str().unwrap_or_default();
        let id = params["id"].as_str().unwrap_or_default();
        return Ok(engine::fake_library_save_result(
            kind,
            id,
            method == methods::LIBRARY_SAVE,
        ));
    }
    let result = engine::request(method, params).await?;
    engine::library_save_result_of(&result)
}

#[tauri::command]
pub async fn library_save(kind: String, id: String) -> Result<LibrarySaveResult, EngineError> {
    library_write(methods::LIBRARY_SAVE, kind, id).await
}

#[tauri::command]
pub async fn library_remove(kind: String, id: String) -> Result<LibrarySaveResult, EngineError> {
    library_write(methods::LIBRARY_REMOVE, kind, id).await
}

#[tauri::command]
pub async fn catalog_suggest(
    query: String,
    limit: Option<u32>,
) -> Result<Vec<CatalogSuggestion>, EngineError> {
    let params = engine::catalog_suggest_params(query, limit)?;
    if engine::fake_enabled() {
        let query = params
            .get("query")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        let limit = params
            .get("limit")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(u64::from(talune_protocol::search_limits::DEFAULT))
            as u32;
        return Ok(engine::fake_catalog_suggest(query, limit));
    }
    let result = engine::request(methods::SUGGEST, params).await?;
    Ok(engine::catalog_suggest_of(&result))
}

#[tauri::command]
pub async fn downloads_list() -> Result<LibraryPage, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::fake_downloads_page());
    }
    let page = engine::request(methods::DOWNLOADS_LIST, json!({})).await?;
    engine::library_page_of(&page)
}

#[tauri::command]
pub async fn downloads_remove(track_id: i64) -> Result<DownloadsRemoveResult, EngineError> {
    let params = engine::downloads_remove_params(track_id)?;
    if engine::fake_enabled() {
        return Ok(DownloadsRemoveResult {
            track_id,
            removed: true,
        });
    }
    let result = engine::request(methods::DOWNLOADS_REMOVE, params).await?;
    engine::downloads_remove_of(&result)
}

#[tauri::command]
pub async fn cache_tamanho(app: AppHandle) -> Result<CacheTamanho, EngineError> {
    let diretorio = app.path().app_cache_dir().map_err(|_| {
        EngineError::new(
            "cache_indisponivel",
            "diretório de cache indisponível",
            false,
        )
    })?;
    Ok(engine::somar_cache(&diretorio))
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CacheLimparResultado {
    pub removed: u64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CachePodarResultado {
    pub removed: u64,
    pub freed_bytes: u64,
}

#[tauri::command]
pub async fn cache_limpar() -> Result<CacheLimparResultado, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::fake_cache_limpar());
    }
    let result = engine::request(methods::CACHE_CLEAR, json!({})).await?;
    engine::cache_limpar_of(&result)
}

#[tauri::command]
pub async fn cache_podar() -> Result<CachePodarResultado, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::fake_cache_podar());
    }
    let result = engine::request(methods::CACHE_PRUNE, json!({})).await?;
    engine::cache_podar_of(&result)
}

#[tauri::command]
pub async fn library_sync(mode: Option<String>) -> Result<LibrarySync, EngineError> {
    let params = library_sync_params(mode);
    if engine::fake_enabled() {
        return Ok(engine::fake_library_sync());
    }
    let sync = engine::request("library.sync", params).await?;
    Ok(engine::library_sync_of(&sync))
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
pub async fn catalog_explore(
    limit: Option<u32>,
    country: Option<String>,
    locale: Option<String>,
) -> Result<CatalogHomePage, EngineError> {
    let params = engine::catalog_explore_params(limit, country, locale)?;
    if engine::fake_enabled() {
        return Ok(engine::fake_catalog_explore());
    }
    let page = engine::request(methods::CATALOG_EXPLORE, params).await?;
    engine::catalog_explore_of(&page)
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
pub async fn catalog_playlist(id: String) -> Result<CatalogDetailPage, EngineError> {
    let params = engine::catalog_detail_params(id)?;
    if engine::fake_enabled() {
        return engine::fake_catalog_playlist(
            params.get("id").and_then(|v| v.as_str()).unwrap_or(""),
        );
    }
    let page = engine::request("catalog.playlist", params).await?;
    engine::catalog_detail_of(&page)
}

#[tauri::command]
pub async fn catalog_more(
    cursor: String,
    limit: Option<u32>,
) -> Result<CatalogDetailPage, EngineError> {
    let params = engine::catalog_more_params(cursor, limit)?;
    if engine::fake_enabled() {
        return Ok(engine::fake_catalog_more());
    }
    let page = engine::request("catalog.more", params).await?;
    engine::catalog_detail_of(&page)
}

#[tauri::command]
pub async fn catalog_album_credits(id: String) -> Result<CatalogAlbumCredits, EngineError> {
    let params = engine::catalog_detail_params(id)?;
    if engine::fake_enabled() {
        return Ok(engine::fake_catalog_album_credits());
    }
    let credits = engine::request(methods::CATALOG_ALBUM_CREDITS, params).await?;
    engine::catalog_album_credits_of(&credits)
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CatalogArtistBio {
    pub source: String,
    pub text: String,
}

#[tauri::command]
pub async fn catalog_album_review(album_id: String) -> Result<Option<CatalogAlbumReview>, EngineError> {
    let params = engine::catalog_detail_params(album_id)?;
    if engine::fake_enabled() {
        return Ok(engine::fake_catalog_album_review());
    }
    let review = engine::request(methods::CATALOG_ALBUM_REVIEW, params).await?;
    engine::catalog_album_review_of(&review)
}

#[tauri::command]
pub async fn catalog_artist_bio(artist_id: String) -> Result<Option<CatalogArtistBio>, EngineError> {
    let params = engine::catalog_detail_params(artist_id)?;
    if engine::fake_enabled() {
        return Ok(engine::fake_catalog_artist_bio());
    }
    let bio = engine::request(methods::CATALOG_ARTIST_BIO, params).await?;
    engine::catalog_artist_bio_of(&bio)
}

#[tauri::command]
pub async fn collection_mixes(
    limit: Option<u32>,
    cursor: Option<String>,
) -> Result<CatalogDetailPage, EngineError> {
    let params = engine::collection_mixes_params(limit, cursor.clone())?;
    if engine::fake_enabled() {
        return Ok(engine::fake_collection_mixes(cursor.as_deref()));
    }
    let page = engine::request(methods::COLLECTION_MIXES, params).await?;
    engine::collection_mixes_of(&page)
}

#[tauri::command]
pub async fn collection_feed(limit: Option<u32>) -> Result<CollectionFeedPage, EngineError> {
    let params = engine::collection_feed_params(limit)?;
    if engine::fake_enabled() {
        return Ok(engine::fake_collection_feed());
    }
    let page = engine::request(methods::COLLECTION_FEED, params).await?;
    engine::collection_feed_of(&page)
}

#[tauri::command]
pub async fn conta_get() -> Result<ContaInfo, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::fake_conta());
    }
    let value = engine::request(methods::ACCOUNT_ME, json!({})).await?;
    engine::conta_of(&value)
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistResultado {
    pub playlist_id: String,
    pub etag: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UploadLancamento {
    pub id: String,
    pub title: String,
    pub artist_name: String,
    pub public: bool,
    pub tracks: u32,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UploadsPagina {
    pub items: Vec<UploadLancamento>,
    pub next: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AtividadeMes {
    pub month: String,
    pub kind: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AtividadeArtistas {
    pub artists: Vec<CatalogDetailItem>,
    pub period: String,
}

#[tauri::command]
pub async fn playlist_create(
    name: String,
    description: Option<String>,
) -> Result<PlaylistResultado, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::fake_playlist_resultado());
    }
    let value = engine::request(
        methods::PLAYLIST_CREATE,
        json!({ "name": name, "description": description }),
    )
    .await?;
    engine::playlist_resultado_of(&value)
}

#[tauri::command]
pub async fn playlist_update(
    playlist_id: String,
    name: Option<String>,
    description: Option<String>,
    etag: String,
) -> Result<PlaylistResultado, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::fake_playlist_resultado());
    }
    let value = engine::request(
        methods::PLAYLIST_UPDATE,
        json!({ "playlist_id": playlist_id, "etag": etag, "name": name, "description": description }),
    )
    .await?;
    engine::playlist_resultado_of(&value)
}

#[tauri::command]
pub async fn playlist_delete(playlist_id: String, etag: String) -> Result<bool, EngineError> {
    if engine::fake_enabled() {
        return Ok(true);
    }
    let value = engine::request(
        methods::PLAYLIST_DELETE,
        json!({ "playlist_id": playlist_id, "etag": etag }),
    )
    .await?;
    Ok(value["deleted"].as_bool().unwrap_or(false))
}

#[tauri::command]
pub async fn playlist_add(
    playlist_id: String,
    etag: String,
    track_ids: Vec<i64>,
) -> Result<PlaylistResultado, EngineError> {
    playlist_tracks(methods::PLAYLIST_ADD, playlist_id, etag, track_ids).await
}

#[tauri::command]
pub async fn playlist_remove(
    playlist_id: String,
    etag: String,
    track_ids: Vec<i64>,
) -> Result<PlaylistResultado, EngineError> {
    playlist_tracks(methods::PLAYLIST_REMOVE, playlist_id, etag, track_ids).await
}

#[tauri::command]
pub async fn playlist_reorder(
    playlist_id: String,
    etag: String,
    track_ids: Vec<i64>,
) -> Result<PlaylistResultado, EngineError> {
    playlist_tracks(methods::PLAYLIST_REORDER, playlist_id, etag, track_ids).await
}

async fn playlist_tracks(
    method: &str,
    playlist_id: String,
    etag: String,
    track_ids: Vec<i64>,
) -> Result<PlaylistResultado, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::fake_playlist_resultado());
    }
    let value = engine::request(
        method,
        json!({ "playlist_id": playlist_id, "etag": etag, "track_ids": track_ids }),
    )
    .await?;
    engine::playlist_resultado_of(&value)
}

#[tauri::command]
pub async fn uploads_list(cursor: Option<String>) -> Result<UploadsPagina, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::fake_uploads());
    }
    let value = engine::request(methods::UPLOADS_LIST, json!({ "cursor": cursor })).await?;
    engine::uploads_of(&value)
}

#[tauri::command]
pub async fn uploads_delete_release(id: String) -> Result<bool, EngineError> {
    if engine::fake_enabled() {
        return Ok(true);
    }
    let value = engine::request(methods::UPLOADS_DELETE_RELEASE, json!({ "id": id })).await?;
    Ok(value["deleted"].as_bool().unwrap_or(false))
}

#[tauri::command]
pub async fn uploads_delete_track(id: String) -> Result<bool, EngineError> {
    if engine::fake_enabled() {
        return Ok(true);
    }
    let value = engine::request(methods::UPLOADS_DELETE_TRACK, json!({ "id": id })).await?;
    Ok(value["deleted"].as_bool().unwrap_or(false))
}

#[tauri::command]
pub async fn activity_timeline() -> Result<Vec<AtividadeMes>, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::fake_atividade_meses());
    }
    let value = engine::request(methods::ACTIVITY_TIMELINE, json!({})).await?;
    engine::atividade_meses_of(&value)
}

#[tauri::command]
pub async fn activity_top_artists(period: String) -> Result<AtividadeArtistas, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::fake_atividade_artistas(period));
    }
    let value = engine::request(methods::ACTIVITY_TOP_ARTISTS, json!({ "period": period })).await?;
    engine::atividade_artistas_of(&value)
}

#[tauri::command]
pub async fn letra_get(track_id: i64) -> Result<LetraPagina, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::fake_letra(track_id));
    }
    let value = engine::request(methods::LYRICS, json!({ "track_id": track_id })).await?;
    engine::letra_of(&value)
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct VideoResultado {
    pub mime: String,
    pub data_base64: String,
}

#[tauri::command]
pub async fn video_get(video_id: String) -> Result<VideoResultado, EngineError> {
    let video_id = video_id.trim();
    if video_id.is_empty() {
        return Err(EngineError::new(
            "video_invalid_id",
            "video_id é obrigatório",
            false,
        ));
    }
    if engine::fake_enabled() {
        return Ok(engine::fake_video_get());
    }
    let value = engine::request(methods::VIDEO_GET, json!({ "video_id": video_id })).await?;
    engine::video_get_of(&value)
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CoverAnimated {
    pub animated: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CrossfadeState {
    pub ms: u32,
}

static FAKE_COVER_ANIMATED: Mutex<Option<bool>> = Mutex::new(None);

#[tauri::command]
pub async fn cover_animated_get() -> Result<CoverAnimated, EngineError> {
    if engine::fake_enabled() {
        let guarda = FAKE_COVER_ANIMATED
            .lock()
            .unwrap_or_else(|erro| erro.into_inner());
        let animated = guarda.unwrap_or(cover_settings::DEFAULT_ANIMATED);
        return Ok(CoverAnimated { animated });
    }
    let result = engine::request(
        methods::SETTINGS_GET,
        json!({"key": cover_settings::KEY_ANIMATED}),
    )
    .await?;
    engine::cover_animated_of(&result)
}

#[tauri::command]
pub async fn cover_animated_set(animated: bool) -> Result<CoverAnimated, EngineError> {
    if engine::fake_enabled() {
        *FAKE_COVER_ANIMATED
            .lock()
            .unwrap_or_else(|erro| erro.into_inner()) = Some(animated);
        return Ok(CoverAnimated { animated });
    }
    let result = engine::request(
        methods::SETTINGS_SET,
        json!({"key": cover_settings::KEY_ANIMATED, "value": animated}),
    )
    .await?;
    engine::cover_animated_of(&result)
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ScrobbleStatus {
    pub connected: bool,
    pub username: Option<String>,
    pub pending: Option<u32>,
    pub enabled: Option<bool>,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ScrobbleChallenge {
    pub login_id: String,
    pub expires_in: u64,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ScrobbleEnabled {
    pub enabled: bool,
}

#[derive(Clone, Debug, Default)]
struct FakeScrobble {
    connected: bool,
    username: Option<String>,
    enabled: bool,
}

static FAKE_SCROBBLE: Mutex<FakeScrobble> = Mutex::new(FakeScrobble {
    connected: false,
    username: None,
    enabled: false,
});

fn fake_scrobble_status() -> ScrobbleStatus {
    let guarda = FAKE_SCROBBLE
        .lock()
        .unwrap_or_else(|erro| erro.into_inner());
    ScrobbleStatus {
        connected: guarda.connected,
        username: guarda.username.clone(),
        pending: Some(0),
        enabled: Some(guarda.enabled),
    }
}

#[tauri::command]
pub async fn scrobble_status() -> Result<ScrobbleStatus, EngineError> {
    if engine::fake_enabled() {
        return Ok(fake_scrobble_status());
    }
    let result = engine::request(methods::SCROBBLE_STATUS, json!({})).await?;
    engine::scrobble_status_of(&result)
}

#[tauri::command]
pub async fn scrobble_login() -> Result<ScrobbleChallenge, EngineError> {
    if engine::fake_enabled() {
        return Ok(ScrobbleChallenge {
            login_id: String::from("scrobble-0001"),
            expires_in: 300,
        });
    }
    let result = engine::request(methods::SCROBBLE_LOGIN, json!({})).await?;
    engine::scrobble_challenge_of(&result)
}

#[tauri::command]
pub async fn scrobble_complete(login_id: String) -> Result<ScrobbleStatus, EngineError> {
    let login_id = login_id.trim();
    if login_id.is_empty() {
        return Err(EngineError::new(
            "invalid_request",
            "login_id é obrigatório",
            false,
        ));
    }
    if engine::fake_enabled() {
        let mut guarda = FAKE_SCROBBLE
            .lock()
            .unwrap_or_else(|erro| erro.into_inner());
        guarda.connected = true;
        guarda.username = Some(String::from("ouvinte42"));
        drop(guarda);
        return Ok(fake_scrobble_status());
    }
    let result = engine::request(methods::SCROBBLE_COMPLETE, json!({"login_id": login_id})).await?;
    engine::scrobble_status_of(&result)
}

#[tauri::command]
pub async fn scrobble_logout() -> Result<ScrobbleStatus, EngineError> {
    if engine::fake_enabled() {
        let mut guarda = FAKE_SCROBBLE
            .lock()
            .unwrap_or_else(|erro| erro.into_inner());
        guarda.connected = false;
        guarda.username = None;
        drop(guarda);
        return Ok(fake_scrobble_status());
    }
    engine::request(methods::SCROBBLE_LOGOUT, json!({})).await?;
    let result = engine::request(methods::SCROBBLE_STATUS, json!({})).await?;
    engine::scrobble_status_of(&result)
}

#[tauri::command]
pub async fn scrobble_enabled_get() -> Result<ScrobbleEnabled, EngineError> {
    if engine::fake_enabled() {
        let guarda = FAKE_SCROBBLE
            .lock()
            .unwrap_or_else(|erro| erro.into_inner());
        return Ok(ScrobbleEnabled {
            enabled: guarda.enabled,
        });
    }
    let result = engine::request(
        methods::SETTINGS_GET,
        json!({"key": scrobble_settings::KEY_ENABLED}),
    )
    .await?;
    engine::scrobble_enabled_of(&result)
}

#[tauri::command]
pub async fn scrobble_enabled_set(enabled: bool) -> Result<ScrobbleEnabled, EngineError> {
    if engine::fake_enabled() {
        let mut guarda = FAKE_SCROBBLE
            .lock()
            .unwrap_or_else(|erro| erro.into_inner());
        guarda.enabled = enabled;
        return Ok(ScrobbleEnabled { enabled });
    }
    let result = engine::request(
        methods::SETTINGS_SET,
        json!({"key": scrobble_settings::KEY_ENABLED, "value": enabled}),
    )
    .await?;
    engine::scrobble_enabled_of(&result)
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExplicitAllow {
    pub allowed: bool,
}

static FAKE_EXPLICIT_ALLOW: Mutex<bool> = Mutex::new(true);

#[tauri::command]
pub async fn explicit_allow_get() -> Result<ExplicitAllow, EngineError> {
    if engine::fake_enabled() {
        let allowed = FAKE_EXPLICIT_ALLOW
            .lock()
            .unwrap_or_else(|erro| erro.into_inner());
        return Ok(ExplicitAllow { allowed: *allowed });
    }
    let result = engine::request(
        methods::SETTINGS_GET,
        json!({"key": content_settings::KEY_ALLOW_EXPLICIT}),
    )
    .await?;
    engine::explicit_allow_of(&result)
}

#[tauri::command]
pub async fn explicit_allow_set(allowed: bool) -> Result<ExplicitAllow, EngineError> {
    if engine::fake_enabled() {
        let mut guarda = FAKE_EXPLICIT_ALLOW
            .lock()
            .unwrap_or_else(|erro| erro.into_inner());
        *guarda = allowed;
        return Ok(ExplicitAllow { allowed });
    }
    let result = engine::request(
        methods::SETTINGS_SET,
        json!({"key": content_settings::KEY_ALLOW_EXPLICIT, "value": allowed}),
    )
    .await?;
    engine::explicit_allow_of(&result)
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JanelaFecharOculta {
    pub oculta: bool,
}

pub struct FecharOcultaJanela(pub Mutex<bool>);

#[cfg(any(windows, target_os = "linux", test))]
pub fn deve_ocultar_janela(label: &str, oculta: bool) -> bool {
    label == super::JANELA_PRINCIPAL && oculta
}

#[tauri::command]
pub fn janela_fechar_oculta_set(
    app: AppHandle,
    oculta: bool,
    estado: State<'_, FecharOcultaJanela>,
) -> JanelaFecharOculta {
    let mut guarda = estado.0.lock().unwrap_or_else(|erro| erro.into_inner());
    *guarda = oculta;
    drop(guarda);
    janela::gravar(&app, oculta);
    JanelaFecharOculta { oculta }
}

#[tauri::command]
pub fn janela_fechar_oculta_get(estado: State<'_, FecharOcultaJanela>) -> JanelaFecharOculta {
    let guarda = estado.0.lock().unwrap_or_else(|erro| erro.into_inner());
    JanelaFecharOculta { oculta: *guarda }
}

pub fn restaurar_fechar_oculta(app: &AppHandle) {
    let oculta = janela::ler(app);
    let Some(estado) = app.try_state::<FecharOcultaJanela>() else {
        return;
    };
    let mut guarda = estado.0.lock().unwrap_or_else(|erro| erro.into_inner());
    *guarda = oculta;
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
    source: Option<QueueSourceDto>,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            if let Some(raw) = track_id.as_deref() {
                if let Some(pos) = fake_catalog().iter().position(|t| t.track_id == raw) {
                    player.index = pos;
                }
            }
            if source.is_some() {
                player.source = source.clone();
            }
            player.is_playing = true;
            player.sem_faixa = false;
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    match track_id {
        Some(raw) => {
            let id = parse_track_id(&raw)?;
            let source = source.as_ref().map(QueueSourceDto::para_wire);
            engine::request("play", json!({"tracks": [id], "source": source})).await?;
        }
        None => {
            engine::request("resume", json!({})).await?;
        }
    }
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn queue_play_list(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
    track_ids: Vec<String>,
    index: usize,
    source: Option<QueueSourceDto>,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            player.index = index.min(fake_catalog().len().saturating_sub(1));
            if source.is_some() {
                player.source = source.clone();
            }
            player.is_playing = true;
            player.sem_faixa = false;
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    let ids: Result<Vec<i64>, EngineError> =
        track_ids.iter().map(|id| parse_track_id(id)).collect();
    let ids = ids?;
    let source = source.as_ref().map(QueueSourceDto::para_wire);
    engine::request(
        "play",
        json!({"tracks": ids, "index": index, "source": source}),
    )
    .await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn queue_play_shuffled(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
    track_ids: Vec<String>,
    source: Option<QueueSourceDto>,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            player.index = 0;
            player.shuffled = true;
            if source.is_some() {
                player.source = source.clone();
            }
            player.is_playing = true;
            player.sem_faixa = false;
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    let ids: Result<Vec<i64>, EngineError> =
        track_ids.iter().map(|id| parse_track_id(id)).collect();
    let ids = ids?;
    let source = source.as_ref().map(QueueSourceDto::para_wire);
    engine::request(
        "play",
        json!({"tracks": ids, "shuffle": true, "source": source}),
    )
    .await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn mute_set(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
    muted: bool,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            player.muted = muted;
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    let body = engine::request("mute.set", json!({"muted": muted})).await?;
    let status = engine::queue_status_of(&body)?;
    engine::remember_status(&status);
    emit_status(&app, &status)?;
    Ok(status)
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
pub async fn player_crossfade_set(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
    ms: u32,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            player.crossfade_ms = ms.min(12_000);
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    engine::request(methods::CROSSFADE_SET, json!({"ms": ms})).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn player_crossfade_get(
    state: State<'_, Mutex<FakePlayer>>,
) -> Result<CrossfadeState, EngineError> {
    if engine::fake_enabled() {
        let player = lock_player(&state)?;
        return Ok(CrossfadeState {
            ms: player.crossfade_ms,
        });
    }
    let result = engine::request(methods::CROSSFADE_GET, json!({})).await?;
    engine::crossfade_of(&result)
}

#[tauri::command]
pub async fn queue_track(track_id: String) -> Result<TrackRef, EngineError> {
    if engine::fake_enabled() || track_id.starts_with("fake-") {
        return Ok(fake_track_ref(&track_id));
    }
    let id = parse_track_id(&track_id)?;
    match engine::request("track", json!({"id": id})).await {
        Ok(body) => Ok(engine::track_ref(&track_id, &body)),
        Err(_) => Ok(fake_track_ref(&track_id)),
    }
}

#[tauri::command]
pub async fn queue_shuffle(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
    seed: Option<u32>,
    pivot: Option<i64>,
    scope: Option<QueueScopeDto>,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            player.shuffled = true;
            let _ = (seed, pivot, scope);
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
    if let Some(scope) = scope {
        params.insert("scope".to_owned(), scope.para_wire());
    }
    engine::request("queue.shuffle", serde_json::Value::Object(params)).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn queue_play_scope(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
    scope: QueueScopeDto,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            player.index = 0;
            player.shuffled = true;
            player.is_playing = true;
            player.sem_faixa = false;
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    engine::request(
        "play",
        json!({"tracks": [], "shuffle": true, "scope": scope.para_wire()}),
    )
    .await?;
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
pub async fn queue_skip_occurrence(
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
    engine::request("queue.skip_occurrence", json!({})).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn queue_restore(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let player = lock_player(&state)?;
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    engine::request("queue.restore", json!({})).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn queue_block_artist(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
    artist_id: String,
    artist_name: Option<String>,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            if !player.blocked_artists.contains(&artist_id) {
                player.blocked_artists.push(artist_id.clone());
            }
            let _ = artist_name;
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    let mut params = serde_json::Map::new();
    params.insert("artist_id".to_owned(), json!(artist_id));
    if let Some(name) = artist_name {
        params.insert("artist_name".to_owned(), json!(name));
    }
    engine::request("queue.block_artist", serde_json::Value::Object(params)).await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub async fn queue_unblock_artist(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
    artist_id: String,
    artist_name: Option<String>,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            player
                .blocked_artists
                .retain(|blocked| blocked != &artist_id);
            let _ = artist_name;
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    let mut params = serde_json::Map::new();
    params.insert("artist_id".to_owned(), json!(artist_id));
    if let Some(name) = artist_name {
        params.insert("artist_name".to_owned(), json!(name));
    }
    engine::request("queue.unblock_artist", serde_json::Value::Object(params)).await?;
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

fn fake_quality_badge(quality: &str) -> (&'static str, &'static str) {
    match quality {
        "LOW" => ("AAC 96 kbps", "lossy"),
        "HIGH" => ("AAC 320 kbps", "lossy"),
        "HI_RES_LOSSLESS" => ("24-bit 192 kHz", "hi_res_192"),
        _ => ("16-bit 44.1 kHz", "lossless"),
    }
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
            let (label, tier) = fake_quality_badge(&quality);
            player.quality_label = Some(label.to_owned());
            player.quality_tier = Some(tier.to_owned());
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
        let status = {
            let mut player = lock_player(&state)?;
            player.exclusive = enabled;
            status_for(&player)?
        };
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
pub async fn device_select(
    app: AppHandle,
    state: State<'_, Mutex<FakePlayer>>,
    device_id: Option<String>,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            player.device_id = device_id;
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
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
    state: State<'_, Mutex<FakePlayer>>,
    track_ids: Vec<String>,
    index: usize,
    source: Option<QueueSourceDto>,
) -> Result<QueueStatus, EngineError> {
    if engine::fake_enabled() {
        let status = {
            let mut player = lock_player(&state)?;
            player.index = index;
            player.sem_faixa = track_ids.is_empty();
            if source.is_some() {
                player.source = source.clone();
            }
            status_for(&player)?
        };
        emit_status(&app, &status)?;
        return Ok(status);
    }
    let mut tracks = Vec::with_capacity(track_ids.len());
    for raw in &track_ids {
        tracks.push(parse_track_id(raw)?);
    }
    let source = source.as_ref().map(QueueSourceDto::para_wire);
    engine::request(
        "queue.set",
        json!({"tracks": tracks, "index": index, "source": source}),
    )
    .await?;
    refresh_and_emit(&app).await
}

#[tauri::command]
pub fn updater_estado(app: AppHandle) -> crate::updater::UpdaterEstado {
    crate::updater::estado_atual(&app)
}

#[tauri::command]
pub async fn updater_verificar(
    app: AppHandle,
) -> Result<crate::updater::UpdaterEstado, EngineError> {
    crate::updater::verificar_agora(&app).await
}

#[tauri::command]
pub async fn updater_baixar_instalar(
    app: AppHandle,
) -> Result<crate::updater::UpdaterEstado, EngineError> {
    crate::updater::baixar_instalar(&app).await
}

#[tauri::command]
pub async fn updater_instalar(
    app: AppHandle,
) -> Result<crate::updater::UpdaterEstado, EngineError> {
    crate::updater::instalar_agora(&app).await
}

#[tauri::command]
pub fn updater_reiniciar(app: AppHandle) {
    crate::updater::reiniciar(&app);
}

#[tauri::command]
pub fn updater_adiar(app: AppHandle) -> crate::updater::UpdaterEstado {
    crate::updater::adiar(&app)
}

#[tauri::command]
pub fn updater_auto_get(app: AppHandle) -> crate::updater::UpdaterAutomatico {
    crate::updater::UpdaterAutomatico {
        automatico: crate::updater::estado_atual(&app).automatico,
    }
}

#[tauri::command]
pub fn updater_auto_set(app: AppHandle, automatico: bool) -> crate::updater::UpdaterAutomatico {
    let estado = crate::updater::definir_automatico(&app, automatico);
    crate::updater::UpdaterAutomatico {
        automatico: estado.automatico,
    }
}

// Comandos do lote B (coleção, pastas, capa, uploads).


#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PastaDto {
    pub id: String,
    pub name: String,
    pub playlist_ids: Vec<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PastasPagina {
    pub folders: Vec<PastaDto>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PastaCriada {
    pub folder: PastaDto,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PastaApagada {
    pub folder_id: String,
    pub deleted: bool,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PastaMovida {
    pub playlist_id: String,
    pub folder_id: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SalvarItem {
    pub kind: String,
    pub id: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SalvarPagina {
    pub items: Vec<SalvarItem>,
    pub next: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UploadCriado {
    pub id: String,
}

fn pasta_de(valor: &payloads::PlaylistFolder) -> PastaDto {
    PastaDto {
        id: valor.id.clone(),
        name: valor.name.clone(),
        playlist_ids: valor.playlist_ids.clone(),
    }
}

fn pastas_of(value: &Value) -> Result<PastasPagina, EngineError> {
    let resultado: payloads::FoldersListResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("pastas fora do contrato"))?;
    Ok(PastasPagina {
        folders: resultado.folders.iter().map(pasta_de).collect(),
    })
}

fn pasta_criada_of(value: &Value) -> Result<PastaCriada, EngineError> {
    let resultado: payloads::FolderCreateResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("pastas fora do contrato"))?;
    Ok(PastaCriada {
        folder: pasta_de(&resultado.folder),
    })
}

fn pasta_apagada_of(value: &Value) -> Result<PastaApagada, EngineError> {
    let resultado: payloads::FolderDeleteResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("pastas fora do contrato"))?;
    Ok(PastaApagada {
        folder_id: resultado.folder_id,
        deleted: resultado.deleted,
    })
}

fn pasta_movida_of(value: &Value) -> Result<PastaMovida, EngineError> {
    let resultado: payloads::FolderMoveResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("pastas fora do contrato"))?;
    Ok(PastaMovida {
        playlist_id: resultado.playlist_id,
        folder_id: resultado.folder_id,
    })
}

fn salvar_of(value: &Value) -> Result<SalvarPagina, EngineError> {
    let itens = value["items"]
        .as_array()
        .ok_or_else(|| EngineError::protocol("salvar fora do contrato"))?;
    let mut items = Vec::with_capacity(itens.len());
    for item in itens {
        let kind = item["kind"]
            .as_str()
            .ok_or_else(|| EngineError::protocol("salvar fora do contrato"))?;
        let id = item["id"]
            .as_str()
            .ok_or_else(|| EngineError::protocol("salvar fora do contrato"))?;
        items.push(SalvarItem {
            kind: kind.to_string(),
            id: id.to_string(),
        });
    }
    Ok(SalvarPagina {
        items,
        next: value["next"].as_str().map(str::to_string),
    })
}

fn upload_criado_of(value: &Value) -> Result<UploadCriado, EngineError> {
    let resultado: payloads::UploadCreateResult = serde_json::from_value(value.clone())
        .map_err(|_| EngineError::protocol("uploads fora do contrato"))?;
    Ok(UploadCriado { id: resultado.id })
}

pub fn fake_pastas() -> PastasPagina {
    PastasPagina {
        folders: vec![PastaDto {
            id: "fake-pasta".to_string(),
            name: "Pasta Fixture".to_string(),
            playlist_ids: vec!["fake-playlist".to_string()],
        }],
    }
}

pub fn fake_pasta_criada(name: &str) -> PastaCriada {
    PastaCriada {
        folder: PastaDto {
            id: "fake-pasta".to_string(),
            name: name.to_string(),
            playlist_ids: vec![],
        },
    }
}

pub fn fake_salvar() -> SalvarPagina {
    SalvarPagina {
        items: vec![SalvarItem {
            kind: "track".to_string(),
            id: "fake-track".to_string(),
        }],
        next: None,
    }
}

pub fn fake_upload_criado() -> UploadCriado {
    UploadCriado {
        id: "fake-upload".to_string(),
    }
}

#[tauri::command]
pub async fn salvar_mais_tarde_listar(cursor: Option<String>) -> Result<SalvarPagina, EngineError> {
    if engine::fake_enabled() {
        return Ok(fake_salvar());
    }
    let value =
        engine::request(methods::COLLECTION_SAVE_LATER, json!({ "cursor": cursor })).await?;
    salvar_of(&value)
}

#[tauri::command]
pub async fn salvar_mais_tarde_definir(
    kind: String,
    id: String,
    salvar: bool,
) -> Result<(), EngineError> {
    if engine::fake_enabled() {
        return Ok(());
    }
    let method = if salvar {
        methods::COLLECTION_SAVE_LATER_ADD
    } else {
        methods::COLLECTION_SAVE_LATER_REMOVE
    };
    engine::request(method, json!({ "kind": kind, "id": id })).await?;
    Ok(())
}

#[tauri::command]
pub async fn pastas_listar() -> Result<PastasPagina, EngineError> {
    if engine::fake_enabled() {
        return Ok(fake_pastas());
    }
    let value = engine::request(methods::FOLDERS_LIST, json!({})).await?;
    pastas_of(&value)
}

#[tauri::command]
pub async fn pastas_criar(name: String) -> Result<PastaCriada, EngineError> {
    if engine::fake_enabled() {
        return Ok(fake_pasta_criada(&name));
    }
    let value = engine::request(methods::FOLDERS_CREATE, json!({ "name": name })).await?;
    pasta_criada_of(&value)
}

#[tauri::command]
pub async fn pastas_apagar(folder_id: String) -> Result<PastaApagada, EngineError> {
    if engine::fake_enabled() {
        return Ok(PastaApagada {
            folder_id,
            deleted: true,
        });
    }
    let value = engine::request(methods::FOLDERS_DELETE, json!({ "folder_id": folder_id })).await?;
    pasta_apagada_of(&value)
}

#[tauri::command]
pub async fn pastas_mover(
    playlist_id: String,
    folder_id: Option<String>,
) -> Result<PastaMovida, EngineError> {
    if engine::fake_enabled() {
        return Ok(PastaMovida {
            playlist_id,
            folder_id,
        });
    }
    let value = engine::request(
        methods::FOLDERS_MOVE,
        json!({ "playlist_id": playlist_id, "folder_id": folder_id }),
    )
    .await?;
    pasta_movida_of(&value)
}

#[tauri::command]
pub async fn playlist_definir_capa(
    playlist_id: String,
    etag: String,
    image_base64: String,
    content_type: Option<String>,
) -> Result<PlaylistResultado, EngineError> {
    if engine::fake_enabled() {
        return Ok(engine::fake_playlist_resultado());
    }
    let value = engine::request(
        methods::PLAYLIST_COVER,
        json!({
            "playlist_id": playlist_id,
            "etag": etag,
            "image_base64": image_base64,
            "content_type": content_type,
        }),
    )
    .await?;
    engine::playlist_resultado_of(&value)
}

#[tauri::command]
pub async fn uploads_criar_release(
    title: String,
    artist_id: String,
) -> Result<UploadCriado, EngineError> {
    if engine::fake_enabled() {
        return Ok(fake_upload_criado());
    }
    let value = engine::request(
        methods::UPLOADS_CREATE_RELEASE,
        json!({ "title": title, "artist_id": artist_id }),
    )
    .await?;
    upload_criado_of(&value)
}

#[tauri::command]
pub async fn uploads_criar_faixa(
    title: String,
    release_id: String,
    artist_id: String,
) -> Result<UploadCriado, EngineError> {
    if engine::fake_enabled() {
        return Ok(fake_upload_criado());
    }
    let value = engine::request(
        methods::UPLOADS_CREATE_TRACK,
        json!({
            "title": title,
            "release_id": release_id,
            "artist_id": artist_id,
        }),
    )
    .await?;
    upload_criado_of(&value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn montar_info_carrega_plataforma_e_material() {
        let info = montar_info("windows", Some("mica"), true);

        assert_eq!(info.plataforma, "windows");
        assert_eq!(info.material, Some("mica"));
        assert!(info.trace);
        assert!(!info.version.is_empty());

        let sem_material = montar_info(std::env::consts::OS, None, false);

        assert_eq!(sem_material.plataforma, std::env::consts::OS);
        assert_eq!(sem_material.material, None);
        assert!(!sem_material.trace);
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
    fn comando_abrir_navegador_usa_programa_do_sistema() {
        let url = "https://login.tidal.com/authorize";
        let (programa, args) = comando_abrir_navegador(url);
        #[cfg(windows)]
        {
            assert_eq!(programa, "cmd");
            assert_eq!(
                args,
                vec![
                    String::from("/C"),
                    String::from("start"),
                    String::new(),
                    String::from(url),
                ]
            );
        }
        #[cfg(target_os = "macos")]
        {
            assert_eq!(programa, "open");
            assert_eq!(args, vec![String::from(url)]);
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            assert_eq!(programa, "xdg-open");
            assert_eq!(args, vec![String::from(url)]);
        }
    }

    #[test]
    fn comando_abrir_navegador_passa_a_url_como_argumento_unico() {
        let url = "https://login.tidal.com/authorize?response_type=code";
        let (programa, args) = comando_abrir_navegador(url);

        assert!(!programa.is_empty());
        assert!(!programa.contains(url));
        assert!(args.iter().any(|arg| arg == url));
    }

    #[test]
    fn auth_abrir_navegador_rejeita_uri_invalida_sem_tocar_no_so() {
        let erro = auth_abrir_navegador(String::from("https://example.com/entrar"))
            .expect_err("host fora do tidal");

        assert_eq!(erro.code, "invalid_request");
        assert!(!erro.retryable);
    }

    #[tokio::test]
    async fn suggest_rejeita_consulta_vazia_sem_chamar_o_engine() {
        let erro = catalog_suggest(String::new(), None)
            .await
            .expect_err("consulta vazia");

        assert_eq!(erro.code, "invalid_request");
        assert!(!erro.retryable);
    }

    #[tokio::test]
    async fn downloads_remove_rejeita_id_invalido_sem_chamar_o_engine() {
        let erro = downloads_remove(0).await.expect_err("id zero");

        assert_eq!(erro.code, "invalid_request");
        assert!(!erro.retryable);
    }

    #[test]
    fn fechar_oculta_so_na_janela_principal_e_com_preferencia_ligada() {
        assert!(deve_ocultar_janela("main", true));
        assert!(!deve_ocultar_janela("talune-auth", true));
        assert!(!deve_ocultar_janela("main", false));
    }

    #[test]
    fn fechar_oculta_nasce_desligado() {
        let estado = FecharOcultaJanela(Mutex::new(false));

        assert!(!*estado.0.lock().unwrap_or_else(|erro| erro.into_inner()));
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
    fn parse_track_id_accepts_only_numeric() {
        assert_eq!(parse_track_id("12345").unwrap(), 12345);
        assert_eq!(parse_track_id("  6789  ").unwrap(), 6789);
        assert_eq!(
            parse_track_id("fake-1").unwrap_err().code,
            "invalid_request"
        );
        assert_eq!(parse_track_id("abc").unwrap_err().code, "invalid_request");
    }

    #[test]
    fn library_query_params_keep_only_the_present_fields() {
        let minimo = library_query_params(String::from(" albums "), None, None, None).unwrap();

        assert_eq!(minimo, json!({"kind": "albums"}));

        let pagina = library_query_params(
            String::from("tracks"),
            Some(50),
            Some(100),
            Some(String::from(" release ")),
        )
        .unwrap();

        assert_eq!(
            pagina,
            json!({"kind": "tracks", "limit": 50, "offset": 100, "sort": "release"})
        );
    }

    #[test]
    fn library_query_params_reject_empty_kind() {
        assert_eq!(
            library_query_params(String::from("  "), None, None, None)
                .unwrap_err()
                .code,
            "invalid_request"
        );
    }

    #[test]
    fn library_write_params_trim_and_require_kind_and_id() {
        assert_eq!(
            library_write_params(String::from(" track "), String::from(" 7 ")).unwrap(),
            json!({"kind": "track", "id": "7"})
        );
        for (kind, id) in [("", "1"), ("track", "  "), ("  ", "")] {
            assert_eq!(
                library_write_params(String::from(kind), String::from(id))
                    .unwrap_err()
                    .code,
                "invalid_request"
            );
        }
    }

    #[test]
    fn library_save_and_remove_use_the_wire_methods() {
        assert_eq!(methods::LIBRARY_SAVE, "library.save");
        assert_eq!(methods::LIBRARY_REMOVE, "library.remove");
    }

    #[test]
    fn library_sync_defaults_to_full_mode() {
        assert_eq!(library_sync_params(None), json!({"mode": "full"}));
        assert_eq!(
            library_sync_params(Some(String::from(" "))),
            json!({"mode": "full"})
        );
        assert_eq!(
            library_sync_params(Some(String::from("incremental"))),
            json!({"mode": "incremental"})
        );
    }

    #[test]
    fn fake_library_page_slices_by_offset_and_keeps_total() {
        let primeira = engine::fake_library_page("albums", 1, 0);
        assert_eq!(primeira.items.len(), 1);
        assert!(primeira.total > 1);
        assert_eq!(primeira.items[0].item_type, "album");

        let segunda = engine::fake_library_page("albums", 1, 1);
        assert_eq!(segunda.total, primeira.total);
        assert_ne!(segunda.items[0].id, primeira.items[0].id);

        let vazia = engine::fake_library_page("future", 50, 0);
        assert_eq!(vazia.total, 0);
        assert!(vazia.items.is_empty());
    }

    #[test]
    fn fake_library_stats_and_sync_share_the_counts() {
        let stats = engine::fake_library_stats();
        let sync = engine::fake_library_sync();

        assert_eq!(stats.tracks, sync.tracks);
        assert_eq!(stats.albums, sync.albums);
        assert_eq!(stats.artists, sync.artists);
        assert_eq!(stats.playlists, sync.playlists);
        assert_eq!(stats.downloads, 0);
        assert_eq!(stats.history, 0);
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

    #[test]
    fn salvar_parseia_itens_e_cursor_do_dispatch() {
        let pagina = salvar_of(&json!({
            "items": [{ "kind": "track", "id": "t1" }, { "kind": "album", "id": "a1" }],
            "next": "cur-1",
        }))
        .expect("salvar no contrato");

        assert_eq!(pagina.items.len(), 2);
        assert_eq!(pagina.items[0].kind, "track");
        assert_eq!(pagina.next.as_deref(), Some("cur-1"));
    }

    #[test]
    fn salvar_rejeita_item_sem_kind() {
        assert!(salvar_of(&json!({ "items": [{ "id": "t1" }], "next": None::<String> })).is_err());
    }

    #[test]
    fn pastas_parseiam_lista_criacao_remocao_e_movimento() {
        let lista = pastas_of(&json!({
            "folders": [{ "id": "p1", "name": "Treino", "playlist_ids": ["pl1"] }],
        }))
        .expect("pastas no contrato");
        assert_eq!(lista.folders[0].playlist_ids, vec!["pl1"]);

        let criada = pasta_criada_of(&json!({
            "folder": { "id": "p2", "name": "Nova", "playlist_ids": [] },
        }))
        .expect("criação no contrato");
        assert_eq!(criada.folder.name, "Nova");

        let apagada = pasta_apagada_of(&json!({ "folder_id": "p1", "deleted": true }))
            .expect("remoção no contrato");
        assert!(apagada.deleted);

        let movida = pasta_movida_of(&json!({ "playlist_id": "pl1", "folder_id": None::<String> }))
            .expect("movimento no contrato");
        assert!(movida.folder_id.is_none());
    }

    #[test]
    fn upload_criado_traz_o_id() {
        let criado = upload_criado_of(&json!({ "id": "r1" })).expect("upload no contrato");
        assert_eq!(criado.id, "r1");
    }

    #[test]
    fn fakes_locais_nunca_vazam_vazio() {
        assert!(!fake_pastas().folders.is_empty());
        assert!(!fake_salvar().items.is_empty());
        assert!(!fake_upload_criado().id.is_empty());
        assert!(!fake_pasta_criada("X").folder.name.is_empty());
    }
}
