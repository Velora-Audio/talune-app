use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Value};

pub const PROTOCOL_MAJOR: u16 = 1;
pub const PROTOCOL_MINOR: u16 = 5;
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

    pub const ALL: &[&str] = &[
        PLAYBACK,
        LIBRARY,
        CATALOG,
        LYRICS,
        EVENTS,
        AUTH,
        AUTH_DEVICE,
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
    pub const DEVICES_LIST: &str = "devices.list";
    pub const DEVICE_SELECT: &str = "device.select";
    pub const EXCLUSIVE_SET: &str = "exclusive.set";
    pub const VOLUME_SET: &str = "volume.set";
    pub const CACHE_STATS: &str = "cache.stats";
    pub const CACHE_PRUNE: &str = "cache.prune";
    pub const CACHE_CLEAR: &str = "cache.clear";
    pub const LIBRARY_STATS: &str = "library.stats";
    pub const LIBRARY_SYNC: &str = "library.sync";
    pub const AUTH_STATUS: &str = "auth.status";
    pub const AUTH_LOGIN: &str = "auth.login";
    pub const AUTH_LOGOUT: &str = "auth.logout";
    pub const SETTINGS_GET: &str = "settings.get";
    pub const SETTINGS_SET: &str = "settings.set";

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
        DEVICES_LIST,
        DEVICE_SELECT,
        EXCLUSIVE_SET,
        VOLUME_SET,
        CACHE_STATS,
        CACHE_PRUNE,
        CACHE_CLEAR,
        LIBRARY_STATS,
        LIBRARY_SYNC,
        AUTH_STATUS,
        AUTH_LOGIN,
        AUTH_LOGOUT,
        SETTINGS_GET,
        SETTINGS_SET,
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

pub mod repeat_modes {
    pub const OFF: &str = "Off";
    pub const ALL: &str = "All";
    pub const ONE: &str = "One";
}

pub mod auth_flows {
    pub const DEVICE: &str = "device";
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
    pub struct PlaybackState {
        pub status: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub buffering: Option<bool>,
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
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub buffering: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub seq: Option<u64>,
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
}
