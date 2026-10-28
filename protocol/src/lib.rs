use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Value};

pub const PROTOCOL_MAJOR: u16 = 1;
pub const PROTOCOL_MINOR: u16 = 1;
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
}

impl Hello {
    pub fn server(peer: Peer, capabilities: Vec<String>) -> Self {
        Self {
            protocol: ProtocolVersion::CURRENT,
            server: Some(peer),
            client: None,
            capabilities,
        }
    }

    pub fn client(peer: Peer) -> Self {
        Self {
            protocol: ProtocolVersion::CURRENT,
            server: None,
            client: Some(peer),
            capabilities: Vec::new(),
        }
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
            result: Some(result),
            error: None,
        }
    }

    pub fn error(id: u64, error: ProtocolError) -> Self {
        Self {
            id,
            result: None,
            error: Some(error),
        }
    }

    pub fn is_valid(&self) -> bool {
        self.result.is_some() != self.error.is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

impl Event {
    pub fn new(method: impl Into<String>, params: Value) -> Self {
        Self {
            method: method.into(),
            params,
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

pub mod capabilities {
    pub const PLAYBACK: &str = "playback";
    pub const LIBRARY: &str = "library";
    pub const CATALOG: &str = "catalog";
    pub const LYRICS: &str = "lyrics";
    pub const EVENTS: &str = "events";

    pub const ALL: &[&str] = &[PLAYBACK, LIBRARY, CATALOG, LYRICS, EVENTS];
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
    pub const QUEUE_GET: &str = "queue.get";
    pub const QUEUE_SET: &str = "queue.set";
    pub const DEVICES_LIST: &str = "devices.list";
    pub const DEVICE_SELECT: &str = "device.select";
    pub const EXCLUSIVE_SET: &str = "exclusive.set";
    pub const CACHE_STATS: &str = "cache.stats";
    pub const CACHE_PRUNE: &str = "cache.prune";
    pub const CACHE_CLEAR: &str = "cache.clear";
    pub const LIBRARY_STATS: &str = "library.stats";
    pub const LIBRARY_SYNC: &str = "library.sync";
    pub const SETTINGS_GET: &str = "settings.get";
    pub const SETTINGS_SET: &str = "settings.set";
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
    pub const ERROR: &str = "error";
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

pub mod repeat_modes {
    pub const OFF: &str = "Off";
    pub const ALL: &str = "All";
    pub const ONE: &str = "One";
}

pub mod payloads {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct AudioFormat {
        pub sample_rate: u32,
        pub channels: u16,
        pub bits: u16,
        pub valid_bits: u16,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct PlaybackState {
        pub status: String,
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
    }
}

pub fn error_response(id: u64, code: &str, message: impl Into<String>) -> Message {
    Message::Response(Response::error(id, ProtocolError::new(code, message)))
}

pub fn ok_response(id: u64, result: Value) -> Message {
    Message::Response(Response::ok(id, result))
}

pub fn hello_capabilities() -> Value {
    json!(capabilities::ALL)
}
