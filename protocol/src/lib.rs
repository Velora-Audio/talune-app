use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Value};

pub const PROTOCOL_MAJOR: u16 = 1;
pub const PROTOCOL_MINOR: u16 = 25;
pub const MAX_FRAME_BYTES: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolVersion {
    pub major: u16,
    pub minor: u16,
}

impl ProtocolVersion {
    pub const CURRENT: Self = Self {
        major: PROTOCOL_MAJOR,
        minor: PROTOCOL_MINOR,
    };

    pub fn is_compatible_with(self, other: Self) -> bool {
        self.major == other.major
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Peer {
    pub name: String,
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    pub protocol: ProtocolVersion,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server: Option<Peer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<Peer>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capabilities: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qualities: Option<Vec<payloads::QualityOption>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat_modes: Option<Vec<String>>,
}

impl Hello {
    pub fn server(peer: Peer, capabilities: Vec<String>) -> Self {
        Self {
            protocol: ProtocolVersion::CURRENT,
            server: Some(peer),
            client: None,
            capabilities,
            qualities: Some(Self::default_qualities()),
            repeat_modes: Some(Self::default_repeat_modes()),
        }
    }

    pub fn client(peer: Peer) -> Self {
        Self {
            protocol: ProtocolVersion::CURRENT,
            server: None,
            client: Some(peer),
            capabilities: Vec::new(),
            qualities: None,
            repeat_modes: None,
        }
    }

    pub fn default_qualities() -> Vec<payloads::QualityOption> {
        vec![
            payloads::QualityOption {
                id: payloads::Quality::Low.as_str().to_owned(),
                tier: quality_tiers::LOSSY.to_owned(),
            },
            payloads::QualityOption {
                id: payloads::Quality::High.as_str().to_owned(),
                tier: quality_tiers::LOSSY.to_owned(),
            },
            payloads::QualityOption {
                id: payloads::Quality::Lossless.as_str().to_owned(),
                tier: quality_tiers::LOSSLESS.to_owned(),
            },
            payloads::QualityOption {
                id: payloads::Quality::HiResLossless.as_str().to_owned(),
                tier: quality_tiers::HI_RES.to_owned(),
            },
        ]
    }

    pub fn default_repeat_modes() -> Vec<String> {
        vec![
            repeat_modes::OFF.to_owned(),
            repeat_modes::ALL.to_owned(),
            repeat_modes::ONE.to_owned(),
        ]
    }

    pub fn accepts(&self, other: &Hello) -> bool {
        self.protocol.is_compatible_with(other.protocol)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub id: u64,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

impl Request {
    pub fn new(id: u64, method: impl Into<String>, params: Value) -> Self {
        Self {
            id,
            method: method.into(),
            params,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolError {
    pub code: String,
    pub message: String,
    #[serde(default)]
    pub retryable: bool,
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub details: Value,
}

impl ProtocolError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            retryable: false,
            details: Value::Null,
        }
    }

    pub fn retryable(mut self) -> Self {
        self.retryable = true;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Response {
    pub id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_some"
    )]
    pub result: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ProtocolError>,
}

fn deserialize_some<'de, D>(deserializer: D) -> Result<Option<Value>, D::Error>
where
    D: Deserializer<'de>,
{
    Value::deserialize(deserializer).map(Some)
}

impl Response {
    pub fn ok(id: u64, result: Value) -> Self {
        Self {
            id,
            method: None,
            result: Some(result),
            error: None,
        }
    }

    pub fn error(id: u64, error: ProtocolError) -> Self {
        Self {
            id,
            method: None,
            result: None,
            error: Some(error),
        }
    }

    pub fn ok_for(method: impl Into<String>, id: u64, result: Value) -> Self {
        Self {
            method: Some(method.into()),
            ..Self::ok(id, result)
        }
    }

    pub fn error_for(method: impl Into<String>, id: u64, error: ProtocolError) -> Self {
        Self {
            method: Some(method.into()),
            ..Self::error(id, error)
        }
    }

    pub fn is_valid(&self) -> bool {
        self.result.is_some() != self.error.is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seq: Option<u64>,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

impl Event {
    pub fn new(method: impl Into<String>, params: Value) -> Self {
        Self {
            seq: None,
            method: method.into(),
            params,
        }
    }

    pub fn with_seq(seq: u64, method: impl Into<String>, params: Value) -> Self {
        Self {
            seq: Some(seq),
            ..Self::new(method, params)
        }
    }

    pub fn with_payload<T: Serialize>(
        method: impl Into<String>,
        payload: &T,
    ) -> Result<Self, ProtocolError> {
        let params = serde_json::to_value(payload)
            .map_err(|error| ProtocolError::new(error_codes::INTERNAL, error.to_string()))?;
        Ok(Self::new(method, params))
    }

    pub fn payload<T: DeserializeOwned>(&self) -> Result<T, ProtocolError> {
        serde_json::from_value(self.params.clone())
            .map_err(|error| ProtocolError::new(error_codes::INVALID_MESSAGE, error.to_string()))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Message {
    Hello(Hello),
    Request(Request),
    Response(Response),
    Event(Event),
}

impl Message {
    pub fn parse(line: &str) -> Result<Self, ProtocolError> {
        serde_json::from_str(line)
            .map_err(|error| ProtocolError::new(error_codes::INVALID_MESSAGE, error.to_string()))
    }

    pub fn to_line(&self) -> Result<String, ProtocolError> {
        serde_json::to_string(self)
            .map_err(|error| ProtocolError::new(error_codes::INVALID_MESSAGE, error.to_string()))
    }
}

#[cfg(feature = "fake")]
pub mod fake;

pub mod capabilities {
    pub const PLAYBACK: &str = "playback";
    pub const LIBRARY: &str = "library";
    pub const CATALOG: &str = "catalog";
    pub const LYRICS: &str = "lyrics";
    pub const EVENTS: &str = "events";
    pub const AUTH: &str = "auth";
    pub const AUTH_DEVICE: &str = "auth.device";
    pub const AUTH_EXTERNAL: &str = "auth.external";
    pub const CATALOG_BROWSE: &str = "catalog.browse";
    pub const CATALOG_GUEST: &str = "catalog.guest";
    pub const CATALOG_FEEDS: &str = "catalog.feeds";
    pub const IMAGES: &str = "images";
    pub const VIDEOS: &str = "videos";
    pub const SETTINGS: &str = "settings";
    pub const CACHE_COVERS: &str = "cache_covers";
    pub const LIBRARY_WRITE: &str = "library.write";
    pub const COLLECTION_EXTRAS: &str = "collection.extras";
    pub const COLLECTION_MIXES: &str = "collection.mixes";
    pub const COLLECTION_FEED: &str = "collection.feed";
    pub const SCROBBLE: &str = "scrobble";

    pub const ALL: &[&str] = &[
        PLAYBACK,
        LIBRARY,
        CATALOG,
        LYRICS,
        EVENTS,
        AUTH,
        AUTH_DEVICE,
        AUTH_EXTERNAL,
        CATALOG_BROWSE,
        CATALOG_GUEST,
        CATALOG_FEEDS,
        IMAGES,
        VIDEOS,
        SETTINGS,
        CACHE_COVERS,
        LIBRARY_WRITE,
        COLLECTION_EXTRAS,
        COLLECTION_MIXES,
        COLLECTION_FEED,
        SCROBBLE,
    ];
}

pub mod methods {
    pub const PING: &str = "ping";
    pub const STATUS: &str = "status";
    pub const SEARCH: &str = "search";
    pub const SUGGEST: &str = "suggest";
    pub const TRACK: &str = "track";
    pub const LYRICS: &str = "lyrics";
    pub const PLAY: &str = "play";
    pub const PAUSE: &str = "pause";
    pub const RESUME: &str = "resume";
    pub const STOP: &str = "stop";
    pub const SEEK: &str = "seek";
    pub const NEXT: &str = "next";
    pub const PREVIOUS: &str = "previous";
    pub const QUEUE_GET: &str = "queue.get";
    pub const QUEUE_SET: &str = "queue.set";
    pub const QUEUE_SHUFFLE: &str = "queue.shuffle";
    pub const QUEUE_UNSHUFFLE: &str = "queue.unshuffle";
    pub const DEVICES_LIST: &str = "devices.list";
    pub const DEVICE_SELECT: &str = "device.select";
    pub const EXCLUSIVE_SET: &str = "exclusive.set";
    pub const VOLUME_SET: &str = "volume.set";
    pub const MUTE_SET: &str = "mute.set";
    pub const REPEAT_SET: &str = "repeat.set";
    pub const QUALITY_SET: &str = "quality.set";
    pub const CACHE_STATS: &str = "cache.stats";
    pub const CACHE_PRUNE: &str = "cache.prune";
    pub const CACHE_CLEAR: &str = "cache.clear";
    pub const LIBRARY_STATS: &str = "library.stats";
    pub const LIBRARY_SYNC: &str = "library.sync";
    pub const LIBRARY_QUERY: &str = "library.query";
    pub const LIBRARY_SAVE: &str = "library.save";
    pub const LIBRARY_REMOVE: &str = "library.remove";
    pub const LIBRARY_RECENTS: &str = "library.recents";
    pub const LIBRARY_RECENTS_REMOVE: &str = "library.recentsRemove";
    pub const LIBRARY_HISTORY: &str = "library.history";
    pub const LIBRARY_RECENT_ALBUMS: &str = "library.recentAlbums";
    pub const AUTH_STATUS: &str = "auth.status";
    pub const AUTH_LOGIN: &str = "auth.login";
    pub const AUTH_COMPLETE: &str = "auth.complete";
    pub const AUTH_LOGOUT: &str = "auth.logout";
    pub const SETTINGS_GET: &str = "settings.get";
    pub const SETTINGS_SET: &str = "settings.set";
    pub const CATALOG_HOME: &str = "catalog.home";
    pub const CATALOG_ARTIST: &str = "catalog.artist";
    pub const CATALOG_ALBUM: &str = "catalog.album";
    pub const CATALOG_PLAYLIST: &str = "catalog.playlist";
    pub const CATALOG_MORE: &str = "catalog.more";
    pub const CATALOG_ALBUM_CREDITS: &str = "catalog.albumCredits";
    pub const COLLECTION_SAVE_LATER: &str = "collection.saveLater";
    pub const COLLECTION_SAVE_LATER_ADD: &str = "collection.saveLaterAdd";
    pub const COLLECTION_SAVE_LATER_REMOVE: &str = "collection.saveLaterRemove";
    pub const COLLECTION_PURCHASES: &str = "collection.purchases";
    pub const COLLECTION_MIXES: &str = "collection.mixes";
    pub const COLLECTION_FEED: &str = "collection.feed";
    pub const CATALOG_EXPLORE: &str = "catalog.explore";
    pub const CATALOG_VIDEO: &str = "catalog.video";
    pub const SCROBBLE_STATUS: &str = "scrobble.status";
    pub const SCROBBLE_LOGIN: &str = "scrobble.login";
    pub const SCROBBLE_COMPLETE: &str = "scrobble.complete";
    pub const SCROBBLE_LOGOUT: &str = "scrobble.logout";
    pub const IMAGE_GET: &str = "image.get";
    pub const VIDEO_GET: &str = "video.get";

    pub const ALL: &[&str] = &[
        PING,
        STATUS,
        SEARCH,
        SUGGEST,
        TRACK,
        LYRICS,
        PLAY,
        PAUSE,
        RESUME,
        STOP,
        SEEK,
        NEXT,
        PREVIOUS,
        QUEUE_GET,
        QUEUE_SET,
        QUEUE_SHUFFLE,
        QUEUE_UNSHUFFLE,
        DEVICES_LIST,
        DEVICE_SELECT,
        EXCLUSIVE_SET,
        VOLUME_SET,
        MUTE_SET,
        REPEAT_SET,
        QUALITY_SET,
        CACHE_STATS,
        CACHE_PRUNE,
        CACHE_CLEAR,
        LIBRARY_STATS,
        LIBRARY_SYNC,
        LIBRARY_QUERY,
        LIBRARY_SAVE,
        LIBRARY_REMOVE,
        LIBRARY_RECENTS,
        LIBRARY_RECENTS_REMOVE,
        LIBRARY_HISTORY,
        LIBRARY_RECENT_ALBUMS,
        AUTH_STATUS,
        AUTH_LOGIN,
        AUTH_COMPLETE,
        AUTH_LOGOUT,
        SETTINGS_GET,
        SETTINGS_SET,
        CATALOG_HOME,
        CATALOG_ARTIST,
        CATALOG_ALBUM,
        CATALOG_PLAYLIST,
        CATALOG_MORE,
        CATALOG_ALBUM_CREDITS,
        COLLECTION_SAVE_LATER,
        COLLECTION_SAVE_LATER_ADD,
        COLLECTION_SAVE_LATER_REMOVE,
        COLLECTION_PURCHASES,
        COLLECTION_MIXES,
        COLLECTION_FEED,
        CATALOG_EXPLORE,
        CATALOG_VIDEO,
        SCROBBLE_STATUS,
        SCROBBLE_LOGIN,
        SCROBBLE_COMPLETE,
        SCROBBLE_LOGOUT,
        IMAGE_GET,
        VIDEO_GET,
    ];
}

pub mod events {
    pub const PLAYBACK_STATE: &str = "playback.state";
    pub const TRACK_STARTED: &str = "track.started";
    pub const TRACK_ENDED: &str = "track.ended";
    pub const POSITION: &str = "position";
    pub const QUEUE_CHANGED: &str = "queue.changed";
    pub const DEVICE_CHANGED: &str = "device.changed";
    pub const DEVICE_LOST: &str = "device.lost";
    pub const DEVICE_RECOVERED: &str = "device.recovered";
    pub const OUTPUT_FALLBACK: &str = "output.fallback";
    pub const PLAYBACK_DENIED: &str = "playback.denied";
    pub const AUTH_CHANGED: &str = "auth.changed";
    pub const LIBRARY_RECENTS_CHANGED: &str = "library.recentsChanged";
    pub const LIBRARY_HISTORY_CHANGED: &str = "library.historyChanged";
    pub const ERROR: &str = "error";

    pub const ALL: &[&str] = &[
        PLAYBACK_STATE,
        TRACK_STARTED,
        TRACK_ENDED,
        POSITION,
        QUEUE_CHANGED,
        DEVICE_CHANGED,
        DEVICE_LOST,
        DEVICE_RECOVERED,
        OUTPUT_FALLBACK,
        PLAYBACK_DENIED,
        AUTH_CHANGED,
        LIBRARY_RECENTS_CHANGED,
        LIBRARY_HISTORY_CHANGED,
        ERROR,
    ];
}

pub mod error_codes {
    pub const INVALID_MESSAGE: &str = "invalid_message";
    pub const INVALID_REQUEST: &str = "invalid_request";
    pub const UNSUPPORTED_METHOD: &str = "unsupported_method";
    pub const UNSUPPORTED_CAPABILITY: &str = "unsupported_capability";
    pub const UNAUTHORIZED: &str = "unauthorized";
    pub const NOT_FOUND: &str = "not_found";
    pub const QUEUE_EMPTY: &str = "queue_empty";
    pub const PLAYBACK_FAILED: &str = "playback_failed";
    pub const RATE_LIMITED: &str = "rate_limited";
    pub const DEVICE_DISCONNECTED: &str = "device_disconnected";
    pub const DEVICE_BUSY: &str = "device_busy";
    pub const DEVICE_NOT_FOUND: &str = "device_not_found";
    pub const FORMAT_UNSUPPORTED: &str = "format_unsupported";
    pub const DECODE_FAILED: &str = "decode_failed";
    pub const INTERNAL: &str = "internal";
}

pub mod playback_states {
    pub const PLAYING: &str = "Playing";
    pub const PAUSED: &str = "Paused";
    pub const STOPPED: &str = "Stopped";
}

pub mod output_modes {
    pub const EXCLUSIVE: &str = "exclusive";
    pub const SHARED: &str = "shared";
}

pub mod queue_scope_kinds {
    pub const TRACKS: &str = "tracks";
    pub const FAVORITES: &str = "favorites";
    pub const ALBUMS: &str = "albums";
    pub const ARTISTS: &str = "artists";
    pub const PLAYLISTS: &str = "playlists";

    pub const ALL: &[&str] = &[TRACKS, FAVORITES, ALBUMS, ARTISTS, PLAYLISTS];
}

pub mod queue_source_kinds {
    pub const LIBRARY: &str = "library";
    pub const SEARCH: &str = "search";
    pub const ALBUM: &str = "album";
    pub const ARTIST: &str = "artist";
    pub const PLAYLIST: &str = "playlist";
    pub const SECTION: &str = "section";

    pub const ALL: &[&str] = &[LIBRARY, SEARCH, ALBUM, ARTIST, PLAYLIST, SECTION];
}

pub mod quality_tiers {
    pub const LOSSY: &str = "lossy";
    pub const LOSSLESS: &str = "lossless";
    pub const HI_RES: &str = "hi_res";
    pub const HI_RES_192: &str = "hi_res_192";

    pub const ALL: &[&str] = &[LOSSY, LOSSLESS, HI_RES, HI_RES_192];
}

pub mod repeat_modes {
    pub const OFF: &str = "Off";
    pub const ALL: &str = "All";
    pub const ONE: &str = "One";
}

pub mod auth_flows {
    pub const DEVICE: &str = "device";
    pub const EXTERNAL: &str = "external";
}

pub mod auth_states {
    pub const PENDING: &str = "pending";
    pub const LOGGED_IN: &str = "logged_in";
    pub const LOGGED_OUT: &str = "logged_out";
    pub const FAILED: &str = "failed";
}

pub mod auth_failures {
    pub const EXPIRED: &str = "expired";
    pub const DENIED: &str = "denied";
    pub const CANCELLED: &str = "cancelled";
    pub const NETWORK: &str = "network";
    pub const INTERNAL: &str = "internal";
}

pub mod catalog_limits {
    pub const MIN: u32 = 1;
    pub const MAX: u32 = 100;
    pub const DEFAULT: u32 = 20;
    pub const DEFAULT_MORE: u32 = 50;
    pub const MAX_CURSOR_LEN: usize = 2048;
}

pub mod image_limits {
    pub const SIZES: &[u32] = &[80, 160, 320, 480, 640, 750, 1080, 1280];
    pub const DEFAULT_SIZE: u32 = 320;
    pub const MAX_SIZE: u32 = 1280;
    pub const MAX_BYTES: usize = 3 * 1024 * 1024;
    pub const MAX_ID_LEN: usize = 256;
    pub const TICKET_PREFIX: &str = "t:";
    pub const TICKET_HEX_LEN: usize = 32;

    pub fn is_size(value: u32) -> bool {
        SIZES.contains(&value)
    }

    pub fn is_ticket(image_id: &str) -> bool {
        image_id.strip_prefix(TICKET_PREFIX).is_some_and(|rest| {
            rest.len() == TICKET_HEX_LEN
                && rest
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        })
    }

    pub fn is_template_id(image_id: &str) -> bool {
        !image_id.is_empty()
            && image_id.len() <= MAX_ID_LEN
            && image_id.split('/').all(|segment| {
                !segment.is_empty() && segment.bytes().all(|byte| byte.is_ascii_alphanumeric())
            })
    }
}

pub mod video_limits {
    pub const SIZES: &[u32] = &[80, 160, 320, 640, 750, 1280];
    pub const MAX_SIZE: u32 = 1280;
    pub const MAX_BYTES: usize = 4 * 1024 * 1024;

    pub fn is_size(value: u32) -> bool {
        SIZES.contains(&value)
    }

    pub fn is_video_id(video_id: &str) -> bool {
        super::image_limits::is_template_id(video_id)
    }
}

pub mod cover_settings {
    pub const KEY_QUALITY: &str = "cover.quality";
    pub const KEY_ANIMATED: &str = "cover.animated";
    pub const KEY_CACHE_BUDGET_MB: &str = "cover.cache_budget_mb";

    pub const ECONOMY: &str = "economy";
    pub const STANDARD: &str = "standard";
    pub const HIGH: &str = "high";
    pub const MAXIMUM: &str = "maximum";

    pub const QUALITIES: &[&str] = &[ECONOMY, STANDARD, HIGH, MAXIMUM];
    pub const DEFAULT_QUALITY: &str = MAXIMUM;
    pub const DEFAULT_ANIMATED: bool = true;
    pub const CACHE_BUDGETS_MB: &[u32] = &[256, 1024, 10240, 30720];
    pub const DEFAULT_CACHE_BUDGET_MB: u32 = 1024;

    pub fn is_key(key: &str) -> bool {
        key == KEY_QUALITY || key == KEY_ANIMATED || key == KEY_CACHE_BUDGET_MB
    }

    pub fn is_quality(value: &str) -> bool {
        QUALITIES.contains(&value)
    }

    pub fn is_cache_budget_mb(value: u32) -> bool {
        CACHE_BUDGETS_MB.contains(&value)
    }
}

pub mod scrobble_settings {
    pub const KEY_ENABLED: &str = "scrobble.enabled";

    pub const DEFAULT_ENABLED: bool = false;

    pub fn is_key(key: &str) -> bool {
        key == KEY_ENABLED
    }
}

pub mod cache_scopes {
    pub const AUDIO: &str = "audio";
    pub const COVERS: &str = "covers";

    pub const ALL: &[&str] = &[AUDIO, COVERS];

    pub fn parse(value: Option<&str>) -> &str {
        value.unwrap_or(AUDIO)
    }

    pub fn is_known(value: &str) -> bool {
        ALL.contains(&value)
    }
}

pub mod catalog_feeds {
    pub const FOR_YOU: &str = "for_you";
    pub const EDITORIAL: &str = "editorial";
    pub const UPLOADS: &str = "uploads";

    pub const ALL: &[&str] = &[FOR_YOU, EDITORIAL, UPLOADS];

    pub fn is_known(value: &str) -> bool {
        ALL.contains(&value)
    }
}

pub mod library_limits {
    pub const MIN: u32 = 1;
    pub const MAX: u32 = 100;
    pub const DEFAULT: u32 = 50;
    pub const DEFAULT_RECENT_DAYS: u32 = 7;
    pub const DEFAULT_RECENT_ENTRIES: u32 = 50;
}

pub mod library_kinds {
    pub const ALBUMS: &str = "albums";
    pub const ARTISTS: &str = "artists";
    pub const TRACKS: &str = "tracks";
    pub const PLAYLISTS: &str = "playlists";
    pub const FAVORITES: &str = "favorites";
    pub const MIXES: &str = "mixes";
    pub const VIDEOS: &str = "videos";

    pub const ALL: &[&str] = &[ALBUMS, ARTISTS, TRACKS, PLAYLISTS, FAVORITES, MIXES, VIDEOS];

    pub fn item_type(kind: &str) -> Option<&'static str> {
        match kind {
            ALBUMS => Some(crate::item_types::ALBUM),
            ARTISTS => Some(crate::item_types::ARTIST),
            TRACKS | FAVORITES => Some(crate::item_types::TRACK),
            PLAYLISTS | MIXES => Some(crate::item_types::PLAYLIST),
            VIDEOS => Some(crate::item_types::VIDEO),
            _ => None,
        }
    }
}

pub mod library_sorts {
    pub const ADDED: &str = "added";
    pub const ALPHABETICAL: &str = "alphabetical";
    pub const RELEASE: &str = "release";
    pub const ARTIST: &str = "artist";

    pub const ALL: &[&str] = &[ADDED, ALPHABETICAL, RELEASE, ARTIST];

    pub fn normalize(value: Option<&str>) -> &str {
        match value {
            Some(value) if ALL.contains(&value) => value,
            _ => ADDED,
        }
    }
}

pub mod search_scopes {
    pub const CATALOG: &str = "catalog";
    pub const LIBRARY: &str = "library";

    pub const ALL: &[&str] = &[CATALOG, LIBRARY];

    pub fn parse(value: Option<&str>) -> &str {
        value.unwrap_or(CATALOG)
    }

    pub fn is_known(value: &str) -> bool {
        ALL.contains(&value)
    }
}

pub mod search_types {
    pub const TRACKS: &str = "tracks";
    pub const ALBUMS: &str = "albums";
    pub const ARTISTS: &str = "artists";
    pub const PLAYLISTS: &str = "playlists";

    pub const ALL: &[&str] = &[TRACKS, ALBUMS, ARTISTS, PLAYLISTS];
}

pub mod search_sorts {
    pub const RELEVANCE: &str = "relevance";
    pub const ADDED: &str = "added";
    pub const UPDATED: &str = "updated";
    pub const ALPHABETICAL: &str = "alphabetical";
    pub const RELEASE: &str = "release";
    pub const ARTIST: &str = "artist";
    pub const LABEL: &str = "label";
    pub const RANDOM: &str = "random";
    pub const LISTEN: &str = "listen";

    pub const ALL: &[&str] = &[
        RELEVANCE,
        ADDED,
        UPDATED,
        ALPHABETICAL,
        RELEASE,
        ARTIST,
        LABEL,
        RANDOM,
        LISTEN,
    ];

    pub const LIBRARY: &[&str] = &[
        ADDED,
        UPDATED,
        ALPHABETICAL,
        RELEASE,
        ARTIST,
        LABEL,
        RANDOM,
        LISTEN,
    ];

    pub fn parse(value: Option<&str>) -> &str {
        value.unwrap_or(RELEVANCE)
    }

    pub fn is_known(value: &str) -> bool {
        ALL.contains(&value)
    }
}

pub mod search_limits {
    pub const MIN: u32 = 1;
    pub const MAX: u32 = 100;
    pub const DEFAULT: u32 = 5;
}

pub mod item_types {
    pub const ARTIST: &str = "artist";
    pub const ALBUM: &str = "album";
    pub const PLAYLIST: &str = "playlist";
    pub const TRACK: &str = "track";
    pub const VIDEO: &str = "video";
}

pub mod library_save_kinds {
    pub const ARTIST: &str = crate::item_types::ARTIST;
    pub const ALBUM: &str = crate::item_types::ALBUM;
    pub const PLAYLIST: &str = crate::item_types::PLAYLIST;
    pub const TRACK: &str = crate::item_types::TRACK;
    pub const VIDEO: &str = crate::item_types::VIDEO;

    pub const ALL: &[&str] = &[ARTIST, ALBUM, PLAYLIST, TRACK, VIDEO];

    pub fn is_known(value: &str) -> bool {
        ALL.contains(&value)
    }
}

pub mod section_kinds {
    pub const POPULAR_ARTISTS: &str = "popular_artists";
    pub const FEATURED_ALBUMS: &str = "featured_albums";
    pub const FEATURED_PLAYLISTS: &str = "featured_playlists";
    pub const NEW_RELEASES: &str = "new_releases";
    pub const TOP_TRACKS: &str = "top_tracks";
    pub const ALBUMS: &str = "albums";
    pub const SINGLES: &str = "singles";
    pub const COMPILATIONS: &str = "compilations";
    pub const SIMILAR_ARTISTS: &str = "similar_artists";
    pub const TRACKS: &str = "tracks";
    pub const TOP_HITS: &str = "top_hits";
    pub const ARTISTS: &str = "artists";
    pub const PLAYLISTS: &str = "playlists";
    pub const RECENTLY_PLAYED: &str = "recently_played";
    pub const MIX_LIST: &str = "mix_list";
    pub const LATEST_RELEASE: &str = "latest_release";
    pub const VIDEOS: &str = "videos";
    pub const SIMILAR_VIDEOS: &str = "similar_videos";
    pub const GENERIC: &str = "generic";
}

pub mod section_layouts {
    pub const GRID: &str = "grid";
    pub const LIST: &str = "list";
    pub const SHORTCUT: &str = "shortcut";
    pub const COMPACT: &str = "compact";
}

pub mod audiences {
    pub const GUEST: &str = "guest";
    pub const USER: &str = "user";
}

pub mod payloads {
    use serde::{Deserialize, Serialize};
    use serde_json::Value;

    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct AudioFormat {
        pub sample_rate: u32,
        pub channels: u16,
        pub bits: u16,
        pub valid_bits: u16,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct QualityOption {
        pub id: String,
        pub tier: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(from = "String", into = "String")]
    pub enum Quality {
        Low,
        High,
        Lossless,
        HiResLossless,
        Unknown(String),
    }

    impl Quality {
        pub const ALL: [Self; 4] = [Self::Low, Self::High, Self::Lossless, Self::HiResLossless];

        pub fn as_str(&self) -> &str {
            match self {
                Self::Low => "LOW",
                Self::High => "HIGH",
                Self::Lossless => "LOSSLESS",
                Self::HiResLossless => "HI_RES_LOSSLESS",
                Self::Unknown(value) => value,
            }
        }

        pub fn parse(value: &str) -> Option<Self> {
            match value.trim().to_ascii_uppercase().as_str() {
                "LOW" => Some(Self::Low),
                "HIGH" => Some(Self::High),
                "LOSSLESS" => Some(Self::Lossless),
                "HI_RES" | "HI_RES_LOSSLESS" => Some(Self::HiResLossless),
                _ => None,
            }
        }

        pub fn rank(&self) -> Option<u8> {
            match self {
                Self::Low => Some(0),
                Self::High => Some(1),
                Self::Lossless => Some(2),
                Self::HiResLossless => Some(3),
                Self::Unknown(_) => None,
            }
        }

        pub fn is_known(&self) -> bool {
            self.rank().is_some()
        }

        pub fn highest<'a>(candidates: impl IntoIterator<Item = &'a Self>) -> Option<&'a Self> {
            candidates
                .into_iter()
                .filter(|quality| quality.is_known())
                .max()
        }

        pub fn min(self, other: Self) -> Self {
            match (self.is_known(), other.is_known()) {
                (true, true) if self <= other => self,
                (true, true) => other,
                (true, false) => self,
                (false, true) => other,
                (false, false) => self,
            }
        }
    }

    impl Ord for Quality {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            match (self, other) {
                (Self::Unknown(left), Self::Unknown(right)) => left.cmp(right),
                (Self::Unknown(_), _) => std::cmp::Ordering::Less,
                (_, Self::Unknown(_)) => std::cmp::Ordering::Greater,
                _ => self.rank().cmp(&other.rank()),
            }
        }
    }

    impl PartialOrd for Quality {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }

    impl From<String> for Quality {
        fn from(value: String) -> Self {
            Self::parse(&value).unwrap_or(Self::Unknown(value))
        }
    }

    impl From<Quality> for String {
        fn from(quality: Quality) -> Self {
            quality.as_str().to_owned()
        }
    }

    impl std::fmt::Display for Quality {
        fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str(self.as_str())
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(from = "String", into = "String")]
    pub enum DenialReason {
        Preview,
        TierTooLow,
        NotEntitled,
        GeoBlocked,
        DrmUnavailable,
        CredentialRevoked,
        Unavailable,
        Unknown(String),
    }

    impl DenialReason {
        pub fn as_str(&self) -> &str {
            match self {
                Self::Preview => "preview",
                Self::TierTooLow => "tier_too_low",
                Self::NotEntitled => "not_entitled",
                Self::GeoBlocked => "geo_blocked",
                Self::DrmUnavailable => "drm_unavailable",
                Self::CredentialRevoked => "credential_revoked",
                Self::Unavailable => "unavailable",
                Self::Unknown(value) => value,
            }
        }

        pub fn parse(value: &str) -> Option<Self> {
            match value.trim().to_ascii_lowercase().as_str() {
                "preview" => Some(Self::Preview),
                "tier_too_low" => Some(Self::TierTooLow),
                "not_entitled" => Some(Self::NotEntitled),
                "geo_blocked" => Some(Self::GeoBlocked),
                "drm_unavailable" => Some(Self::DrmUnavailable),
                "credential_revoked" => Some(Self::CredentialRevoked),
                "unavailable" => Some(Self::Unavailable),
                _ => None,
            }
        }
    }

    impl From<String> for DenialReason {
        fn from(value: String) -> Self {
            Self::parse(&value).unwrap_or(Self::Unknown(value))
        }
    }

    impl From<DenialReason> for String {
        fn from(reason: DenialReason) -> Self {
            reason.as_str().to_owned()
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct PlaybackDenial {
        pub reason: DenialReason,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub detail: Option<String>,
    }

    impl PlaybackDenial {
        pub fn new(reason: DenialReason) -> Self {
            Self {
                reason,
                detail: None,
            }
        }

        pub fn with_detail(reason: DenialReason, detail: impl Into<String>) -> Self {
            Self {
                reason,
                detail: Some(detail.into()),
            }
        }
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct UserProfile {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub username: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub first_name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub last_name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub display_name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub email: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub email_verified: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub artist_id: Option<String>,
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct AuthState {
        pub logged_in: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub tier: Option<Quality>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub expires_at: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub country: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub pending: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub profile: Option<UserProfile>,
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct AuthLoginParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub flow: Option<String>,
    }

    impl AuthLoginParams {
        pub fn flow(&self) -> &str {
            self.flow.as_deref().unwrap_or(crate::auth_flows::DEVICE)
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct AuthCompleteParams {
        pub login_id: String,
        pub callback_url: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct AuthChallenge {
        pub login_id: String,
        pub flow: String,
        pub user_code: String,
        pub verification_uri: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub verification_uri_complete: Option<String>,
        pub expires_in: u64,
        pub interval: u64,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct AuthChanged {
        pub state: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub login_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub reason: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub auth: Option<AuthState>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CatalogItem {
        #[serde(rename = "type")]
        pub item_type: String,
        pub id: String,
        pub title: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub subtitle: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub image_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub duration_ms: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub explicit: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub available: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub quality: Option<Quality>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub quality_tier: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub subtype: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub release_date: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub item_count: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub track_number: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub volume_number: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub artist_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub album_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub followers: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub description: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub video_cover_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub saved: Option<bool>,
    }

    impl CatalogItem {
        pub fn new(
            item_type: impl Into<String>,
            id: impl Into<String>,
            title: impl Into<String>,
        ) -> Self {
            Self {
                item_type: item_type.into(),
                id: id.into(),
                title: title.into(),
                subtitle: None,
                image_id: None,
                duration_ms: None,
                explicit: None,
                available: None,
                quality: None,
                quality_tier: None,
                subtype: None,
                release_date: None,
                item_count: None,
                track_number: None,
                volume_number: None,
                artist_id: None,
                album_id: None,
                followers: None,
                description: None,
                video_cover_id: None,
                saved: None,
            }
        }

        pub fn track_id(&self) -> Option<i64> {
            if self.item_type != crate::item_types::TRACK {
                return None;
            }
            self.id.parse().ok()
        }

        pub fn is_available(&self) -> bool {
            self.available.unwrap_or(true)
        }
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct SearchFilters {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub favorites: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub downloaded: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub hires: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub label: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub artist_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub genre: Option<String>,
    }

    impl SearchFilters {
        pub fn downloaded(&self) -> bool {
            self.downloaded.unwrap_or(false)
        }

        pub fn hires(&self) -> bool {
            self.hires.unwrap_or(false)
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct SearchParams {
        pub query: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub limit: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub scope: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub types: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub sort: Option<String>,
        #[serde(default)]
        pub reverse: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub filters: Option<SearchFilters>,
    }

    impl SearchParams {
        pub fn limit(&self) -> u32 {
            self.limit.unwrap_or(crate::search_limits::DEFAULT)
        }

        pub fn scope(&self) -> &str {
            crate::search_scopes::parse(self.scope.as_deref())
        }

        pub fn sort(&self) -> &str {
            crate::search_sorts::parse(self.sort.as_deref())
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct LibraryQueryParams {
        pub kind: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub limit: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub offset: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub sort: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub downloaded: Option<bool>,
    }

    impl LibraryQueryParams {
        pub fn limit(&self) -> u32 {
            self.limit.unwrap_or(crate::library_limits::DEFAULT)
        }

        pub fn offset(&self) -> u32 {
            self.offset.unwrap_or(0)
        }

        pub fn sort(&self) -> &str {
            crate::library_sorts::normalize(self.sort.as_deref())
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct LibraryQueryResult {
        pub items: Vec<CatalogItem>,
        pub total: u64,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct LibrarySaveParams {
        pub kind: String,
        pub id: String,
    }

    impl LibrarySaveParams {
        pub fn is_known_kind(&self) -> bool {
            crate::library_save_kinds::is_known(&self.kind)
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct LibrarySaveResult {
        pub kind: String,
        pub id: String,
        pub saved: bool,
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct LibraryRecentsParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub day_limit: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub entry_limit: Option<u32>,
    }

    impl LibraryRecentsParams {
        pub fn day_limit(&self) -> u32 {
            self.day_limit
                .unwrap_or(crate::library_limits::DEFAULT_RECENT_DAYS)
        }

        pub fn entry_limit(&self) -> u32 {
            self.entry_limit
                .unwrap_or(crate::library_limits::DEFAULT_RECENT_ENTRIES)
        }

        pub fn is_valid(&self) -> bool {
            crate::library_limits::MIN <= self.day_limit()
                && self.day_limit() <= crate::library_limits::MAX
                && crate::library_limits::MIN <= self.entry_limit()
                && self.entry_limit() <= crate::library_limits::MAX
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct RecentsEntry {
        pub kind: String,
        pub title: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub subtitle: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub item_type: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub item_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub owner: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub image_id: Option<String>,
        pub play_count: u32,
        pub last_played_at: u64,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct RecentsDay {
        pub date: String,
        pub entries: Vec<RecentsEntry>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct LibraryRecentsResult {
        pub days: Vec<RecentsDay>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct LibraryRecentsRemoveParams {
        pub kind: String,
        pub item_id: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct LibraryRecentsRemoveResult {
        pub removed: bool,
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct LibraryHistoryParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub limit: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cursor: Option<String>,
    }

    impl LibraryHistoryParams {
        pub fn limit(&self) -> u32 {
            self.limit.unwrap_or(crate::library_limits::DEFAULT)
        }

        pub fn is_valid(&self) -> bool {
            let cursor_valid = match self.cursor.as_deref() {
                Some(cursor) => {
                    !cursor.is_empty() && cursor.len() <= crate::catalog_limits::MAX_CURSOR_LEN
                }
                None => true,
            };
            cursor_valid
                && (crate::library_limits::MIN..=crate::library_limits::MAX).contains(&self.limit())
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct HistoryEntry {
        pub play_id: u64,
        pub track_id: i64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub title: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub artist: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub album: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub album_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub image_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub duration_ms: Option<u64>,
        pub played_at: u64,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct LibraryHistoryResult {
        pub items: Vec<HistoryEntry>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub next_cursor: Option<String>,
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct LibraryRecentAlbumsParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub limit: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub offset: Option<u32>,
    }

    impl LibraryRecentAlbumsParams {
        pub fn limit(&self) -> u32 {
            self.limit.unwrap_or(crate::library_limits::DEFAULT)
        }

        pub fn offset(&self) -> u32 {
            self.offset.unwrap_or(0)
        }

        pub fn is_valid(&self) -> bool {
            (crate::library_limits::MIN..=crate::library_limits::MAX).contains(&self.limit())
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct RecentAlbumEntry {
        pub album: CatalogItem,
        pub album_saved: bool,
        pub added_at: u64,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub tracks: Vec<CatalogItem>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct LibraryRecentAlbumsResult {
        pub items: Vec<RecentAlbumEntry>,
        pub total: u64,
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct SaveLaterListParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub limit: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cursor: Option<String>,
    }

    impl SaveLaterListParams {
        pub fn limit(&self) -> u32 {
            self.limit.unwrap_or(crate::catalog_limits::DEFAULT)
        }
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CollectionFeedParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub limit: Option<u32>,
    }

    impl CollectionFeedParams {
        pub fn limit(&self) -> u32 {
            self.limit.unwrap_or(crate::catalog_limits::DEFAULT)
        }

        pub fn is_valid(&self) -> bool {
            (crate::catalog_limits::MIN..=crate::catalog_limits::MAX).contains(&self.limit())
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CollectionFeedEntry {
        pub occurred_at: String,
        pub seen: bool,
        pub item: CatalogItem,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CollectionFeedResult {
        pub entries: Vec<CollectionFeedEntry>,
        pub unseen_total: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub images: Option<ImageTemplate>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct SaveLaterPage {
        pub items: Vec<CatalogItem>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub next_cursor: Option<String>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CollectionPurchasesResult {
        pub albums: Vec<CatalogItem>,
        pub tracks: Vec<CatalogItem>,
        pub unreadable: u64,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ImageGetParams {
        pub image_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub size: Option<u32>,
    }

    impl ImageGetParams {
        pub fn size(&self) -> u32 {
            crate::image_limits::MAX_SIZE
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ImageGetResult {
        pub mime: String,
        pub data_base64: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct VideoGetParams {
        pub video_id: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct VideoGetResult {
        pub mime: String,
        pub data_base64: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct SettingsGetParams {
        pub key: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct SettingsSetParams {
        pub key: String,
        pub value: Value,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct SettingsValue {
        pub key: String,
        pub value: Value,
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CacheScopeParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub scope: Option<String>,
    }

    impl CacheScopeParams {
        pub fn scope(&self) -> &str {
            crate::cache_scopes::parse(self.scope.as_deref())
        }

        pub fn is_known_scope(&self) -> bool {
            crate::cache_scopes::is_known(self.scope())
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CacheStatsResult {
        pub files: u64,
        pub bytes: u64,
        pub max_bytes: u64,
        pub oldest: Option<u64>,
        pub newest: Option<u64>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CachePruneResult {
        pub removed: u64,
        pub freed_bytes: u64,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CacheClearResult {
        pub removed: u64,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CatalogSection {
        pub id: String,
        pub kind: String,
        pub title: String,
        pub items: Vec<CatalogItem>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub subtitle: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub layout: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub next_cursor: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub total: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub requires_session: Option<bool>,
    }

    impl CatalogSection {
        pub fn new(
            id: impl Into<String>,
            kind: impl Into<String>,
            title: impl Into<String>,
            items: Vec<CatalogItem>,
        ) -> Self {
            Self {
                id: id.into(),
                kind: kind.into(),
                title: title.into(),
                items,
                subtitle: None,
                layout: None,
                next_cursor: None,
                total: None,
                requires_session: None,
            }
        }

        pub fn locked(
            id: impl Into<String>,
            kind: impl Into<String>,
            title: impl Into<String>,
        ) -> Self {
            Self {
                requires_session: Some(true),
                ..Self::new(id, kind, title, Vec::new())
            }
        }

        pub fn needs_session(&self) -> bool {
            self.requires_session.unwrap_or(false)
        }

        pub fn has_more(&self) -> bool {
            self.next_cursor.is_some()
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ImageTemplate {
        pub url: String,
        pub sizes: Vec<u32>,
    }

    impl ImageTemplate {
        pub fn pick_size(&self, wanted: u32) -> Option<u32> {
            let mut sizes = self.sizes.clone();
            sizes.sort_unstable();
            sizes
                .iter()
                .copied()
                .find(|size| *size >= wanted)
                .or_else(|| sizes.last().copied())
        }

        pub fn url_for(&self, image_id: &str, wanted: u32) -> Option<String> {
            if image_id.is_empty() || image_id.contains("://") {
                return None;
            }
            let size = self.pick_size(wanted)?;
            Some(
                self.url
                    .replace("{id}", image_id)
                    .replace("{size}", &size.to_string()),
            )
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CatalogPage {
        pub sections: Vec<CatalogSection>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub item: Option<CatalogItem>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub audience: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub country: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub locale: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub seed: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub ttl_seconds: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub images: Option<ImageTemplate>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub feeds: Vec<String>,
    }

    impl CatalogPage {
        pub fn new(sections: Vec<CatalogSection>) -> Self {
            Self {
                sections,
                item: None,
                audience: None,
                country: None,
                locale: None,
                seed: None,
                ttl_seconds: None,
                images: None,
                feeds: Vec::new(),
            }
        }

        pub fn is_guest(&self) -> bool {
            self.audience.as_deref() != Some(crate::audiences::USER)
        }

        pub fn section(&self, id: &str) -> Option<&CatalogSection> {
            self.sections.iter().find(|section| section.id == id)
        }
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CatalogHomeParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub feed: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub limit: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub country: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub locale: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub seed: Option<String>,
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CatalogExploreParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub limit: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub country: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub locale: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub seed: Option<String>,
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ScrobbleStatus {
        pub connected: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub username: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub pending: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub enabled: Option<bool>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ScrobbleChallenge {
        pub login_id: String,
        pub verification_uri: String,
        pub expires_in: u64,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ScrobbleCompleteParams {
        pub login_id: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CatalogDetailParams {
        pub id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub limit: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub country: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub locale: Option<String>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CatalogMoreParams {
        pub cursor: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub limit: Option<u32>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CatalogCreditsParams {
        pub id: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct AlbumReview {
        pub source: String,
        pub text: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CreditContributor {
        pub name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub artist_id: Option<String>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CreditRole {
        pub role: String,
        pub contributors: Vec<CreditContributor>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct TrackCredits {
        pub track_id: i64,
        pub roles: Vec<CreditRole>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct AlbumCredits {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub review: Option<AlbumReview>,
        pub roles: Vec<CreditRole>,
        pub tracks: Vec<TrackCredits>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct QueueSource {
        pub kind: String,
        pub title: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub item_type: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub item_id: Option<String>,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct PlaybackState {
        pub status: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub buffering: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub position_ms: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub duration_ms: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub repeat: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source: Option<QueueSource>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub volume: Option<f32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub muted: Option<bool>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct NegotiatedFormat {
        pub sample_rate: u32,
        pub channels: u16,
        pub bits: u16,
        pub valid_bits: u16,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct FallbackInfo {
        pub requested_mode: String,
        pub mode: String,
        pub code: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct TrackDetail {
        pub id: i64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub title: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub artist: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub album: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub artist_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub album_id: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub artists: Vec<TrackArtist>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub image_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub duration_ms: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub images: Option<ImageTemplate>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub qualities: Vec<String>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct TrackArtist {
        pub id: String,
        pub name: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct TrackStarted {
        pub track_id: i64,
        pub index: usize,
        #[serde(flatten)]
        pub format: AudioFormat,
        pub bit_perfect: bool,
        #[serde(default)]
        pub device: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub device_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub mode: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub quality_tier: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub quality_label: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub title: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub artist: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub album: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub image_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub duration_ms: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub output: Option<NegotiatedFormat>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub converted: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fallback: Option<FallbackInfo>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub saved: Option<bool>,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct TrackEnded {
        pub track_id: i64,
        pub seconds: f64,
        pub completed: bool,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Position {
        pub position_ms: u64,
        pub duration_ms: u64,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub struct QueueChanged {
        pub length: usize,
        pub index: usize,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct QueueShuffleScope {
        pub kind: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub seed: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub container: Option<i64>,
    }

    impl QueueShuffleScope {
        pub fn is_known_kind(&self) -> bool {
            crate::queue_scope_kinds::ALL.contains(&self.kind.as_str())
        }

        pub fn needs_container_kind(&self) -> bool {
            matches!(
                self.kind.as_str(),
                crate::queue_scope_kinds::ALBUMS
                    | crate::queue_scope_kinds::ARTISTS
                    | crate::queue_scope_kinds::PLAYLISTS
            )
        }

        pub fn is_valid(&self) -> bool {
            self.is_known_kind() && (self.container.is_none() || self.needs_container_kind())
        }
    }

    fn deserialize_explicit_pivot<'de, D>(deserializer: D) -> Result<Option<Option<i64>>, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Option::<i64>::deserialize(deserializer).map(Some)
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct QueueShuffleParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub seed: Option<u32>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "deserialize_explicit_pivot"
        )]
        pub pivot: Option<Option<i64>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub scope: Option<QueueShuffleScope>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct QueueSnapshot {
        pub tracks: Vec<i64>,
        pub index: usize,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub seed: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub shuffled: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source: Option<QueueSource>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub scope: Option<QueueShuffleScope>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct QueueShuffleResult {
        pub tracks: Vec<i64>,
        pub index: usize,
        pub seed: u32,
        pub shuffled: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source: Option<QueueSource>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct QueueUnshuffleResult {
        pub tracks: Vec<i64>,
        pub index: usize,
        pub seed: Option<u32>,
        pub shuffled: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source: Option<QueueSource>,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct PlayParams {
        pub tracks: Vec<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub index: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub quality: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub device: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub autoplay: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub exclusive: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub start_seconds: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub max_seconds: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source: Option<QueueSource>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub shuffle: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub scope: Option<QueueShuffleScope>,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct SeekParams {
        pub seconds: f64,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct QueueSetParams {
        pub tracks: Vec<i64>,
        pub index: usize,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source: Option<QueueSource>,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct VolumeSetParams {
        pub volume: f32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub force: Option<bool>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct MuteSetParams {
        pub muted: bool,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct RepeatSetParams {
        pub mode: String,
    }

    impl RepeatSetParams {
        pub fn is_known_mode(&self) -> bool {
            [
                crate::repeat_modes::OFF,
                crate::repeat_modes::ALL,
                crate::repeat_modes::ONE,
            ]
            .contains(&self.mode.as_str())
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct QualitySetParams {
        pub quality: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct DeviceSelectParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub device: Option<String>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ExclusiveSetParams {
        pub enabled: bool,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ErrorEvent {
        pub message: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub code: Option<String>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct OutputFallback {
        pub requested_mode: String,
        pub mode: String,
        pub code: String,
        pub message: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct DeviceLost {
        #[serde(default)]
        pub device_id: Option<String>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct DeviceRecovered {
        #[serde(default)]
        pub device_id: Option<String>,
        pub mode: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct DeviceInfo {
        pub id: String,
        pub name: String,
        pub is_default: bool,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct FinishedTrack {
        pub track_id: i64,
        pub seconds: f64,
        pub completed: bool,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct StatusSnapshot {
        pub status: String,
        pub track_id: Option<i64>,
        pub index: usize,
        pub position_ms: u64,
        pub duration_ms: u64,
        #[serde(flatten)]
        pub format: AudioFormat,
        pub device: Option<String>,
        pub bit_perfect: bool,
        pub autoplay: bool,
        pub repeat: String,
        pub volume: f32,
        pub error: Option<String>,
        #[serde(default)]
        pub finished: Vec<FinishedTrack>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub device_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub mode: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fallback_reason: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub buffering: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub seq: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source: Option<QueueSource>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub quality_tier: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub quality_label: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub quality_requested: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub muted: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub volume_locked: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub volume_lock_reason: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub volume_forced: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub output: Option<NegotiatedFormat>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub converted: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fallback: Option<FallbackInfo>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub saved: Option<bool>,
    }
}

pub fn error_response(id: u64, code: &str, message: impl Into<String>) -> Message {
    Message::Response(Response::error(id, ProtocolError::new(code, message)))
}

pub fn error_response_for(
    method: impl Into<String>,
    id: u64,
    code: &str,
    message: impl Into<String>,
) -> Message {
    Message::Response(Response::error_for(
        method,
        id,
        ProtocolError::new(code, message),
    ))
}

pub fn ok_response(id: u64, result: Value) -> Message {
    Message::Response(Response::ok(id, result))
}

pub fn ok_response_for(method: impl Into<String>, id: u64, result: Value) -> Message {
    Message::Response(Response::ok_for(method, id, result))
}

pub fn hello_capabilities() -> Value {
    json!(capabilities::ALL)
}

#[cfg(test)]
mod quality_tests {
    use crate::payloads::{DenialReason, PlaybackDenial, Quality};

    #[test]
    fn parses_quality_aliases() {
        assert_eq!(Quality::parse("HI_RES"), Some(Quality::HiResLossless));
        assert_eq!(
            Quality::parse("HI_RES_LOSSLESS"),
            Some(Quality::HiResLossless)
        );
        assert_eq!(Quality::parse("lossless"), Some(Quality::Lossless));
        assert_eq!(Quality::parse("LOSSLESS_PLUS"), None);
    }

    #[test]
    fn orders_quality() {
        assert!(Quality::HiResLossless > Quality::Lossless);
        assert!(Quality::Lossless > Quality::High);
        assert_eq!(Quality::Lossless.min(Quality::High), Quality::High);
    }

    #[test]
    fn unknown_quality_sorts_below_known() {
        let unknown = Quality::Unknown("MEGA_LOSSLESS".into());
        assert!(unknown < Quality::Low);
        assert!(Quality::Low < Quality::High);
        assert_eq!(Quality::ALL.iter().max(), Some(&Quality::HiResLossless));
    }

    #[test]
    fn unknown_quality_never_raises_the_ceiling() {
        let unknown = Quality::Unknown("MEGA_LOSSLESS".into());
        assert_eq!(Quality::High.min(unknown.clone()), Quality::High);
        assert_eq!(unknown.clone().min(Quality::High), Quality::High);
        assert_eq!(
            Quality::HiResLossless.min(unknown.clone()),
            Quality::HiResLossless
        );
        assert_eq!(unknown.min(Quality::Low), Quality::Low);
    }

    #[test]
    fn unknown_quality_is_never_selected() {
        let unknown = Quality::Unknown("MEGA_LOSSLESS".into());
        let candidates = [unknown.clone(), Quality::Lossless, Quality::High];
        assert_eq!(
            Quality::highest(candidates.iter()),
            Some(&Quality::Lossless)
        );
        assert_eq!(Quality::highest([unknown].iter()), None);
    }

    #[test]
    fn serializes_denial() {
        let denial = PlaybackDenial::with_detail(DenialReason::TierTooLow, "4033");
        let text = serde_json::to_string(&denial).unwrap();
        assert!(text.contains("tier_too_low"));
        assert!(text.contains("4033"));
    }

    #[test]
    fn quality_wire_format() {
        assert_eq!(
            serde_json::to_string(&Quality::HiResLossless).unwrap(),
            "\"HI_RES_LOSSLESS\""
        );
    }

    #[test]
    fn rejects_mqa_and_unstandardized_aliases() {
        assert_eq!(Quality::parse("MQA"), None);
        assert_eq!(Quality::parse("HIRES"), None);
        assert_eq!(Quality::parse("HIRES_LOSSLESS"), None);
        assert_eq!(Quality::parse("MAX"), None);
    }
}

#[cfg(test)]
mod catalog_tests {
    use crate::payloads::{CatalogItem, CatalogPage, CatalogSection, ImageTemplate};
    use crate::{audiences, item_types, section_kinds};

    fn template() -> ImageTemplate {
        ImageTemplate {
            url: "https://images.example/images/{id}/{size}x{size}.jpg".into(),
            sizes: vec![320, 80, 160, 640],
        }
    }

    #[test]
    fn picks_smallest_size_that_covers_the_request() {
        let template = template();
        assert_eq!(template.pick_size(100), Some(160));
        assert_eq!(template.pick_size(160), Some(160));
        assert_eq!(template.pick_size(1), Some(80));
    }

    #[test]
    fn picks_largest_size_when_none_covers() {
        assert_eq!(template().pick_size(2000), Some(640));
    }

    #[test]
    fn empty_sizes_yield_no_url() {
        let template = ImageTemplate {
            url: "https://images.example/{id}/{size}.jpg".into(),
            sizes: Vec::new(),
        };
        assert_eq!(template.url_for("abc", 100), None);
    }

    #[test]
    fn builds_image_url_from_template() {
        assert_eq!(
            template().url_for("aaaa/bbbb/cccc", 150).as_deref(),
            Some("https://images.example/images/aaaa/bbbb/cccc/160x160.jpg")
        );
    }

    #[test]
    fn image_id_that_looks_like_a_url_is_ignored() {
        assert_eq!(template().url_for("https://evil.example/x", 150), None);
        assert_eq!(template().url_for("", 150), None);
    }

    #[test]
    fn track_id_is_decimal_and_only_for_tracks() {
        let track = CatalogItem::new(item_types::TRACK, "67367345", "Faixa");
        assert_eq!(track.track_id(), Some(67367345));
        let album = CatalogItem::new(item_types::ALBUM, "67367345", "Album");
        assert_eq!(album.track_id(), None);
        let broken = CatalogItem::new(item_types::TRACK, "abc", "Faixa");
        assert_eq!(broken.track_id(), None);
    }

    #[test]
    fn missing_available_means_available() {
        let mut item = CatalogItem::new(item_types::TRACK, "1", "Faixa");
        assert!(item.is_available());
        item.available = Some(false);
        assert!(!item.is_available());
    }

    #[test]
    fn locked_section_has_no_items() {
        let section = CatalogSection::locked("made_for_you", section_kinds::GENERIC, "Para voce");
        assert!(section.needs_session());
        assert!(section.items.is_empty());
        assert!(!section.has_more());
    }

    #[test]
    fn page_without_audience_is_guest() {
        let mut page = CatalogPage::new(Vec::new());
        assert!(page.is_guest());
        page.audience = Some(audiences::USER.into());
        assert!(!page.is_guest());
        page.audience = Some("future".into());
        assert!(page.is_guest());
    }

    #[test]
    fn optional_fields_are_omitted_on_the_wire() {
        let item = CatalogItem::new(item_types::ARTIST, "1", "Artista");
        let text = serde_json::to_string(&item).unwrap();
        assert_eq!(text, r#"{"type":"artist","id":"1","title":"Artista"}"#);
    }
}
