use std::time::Duration;

#[cfg(target_os = "macos")]
use std::sync::{Arc, OnceLock};

use serde::Serialize;
use serde_json::{json, Value};
use talune_protocol::{playback_states, ProtocolVersion};

use super::commands::{
    AuthChallenge, AuthStatus, CatalogResults, DeviceSummary, LibraryResults, QueueStatus,
    QueueView, TrackRef, TrackSummary,
};

const HELLO_TIMEOUT: Duration = Duration::from_secs(5);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const SPAWN_RETRY_DELAY: Duration = Duration::from_millis(800);

const FAKE_ENV: &str = "TALUNE_FAKE";
const EVENT_QUEUE_STATUS: &str = "talune://queue-status";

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

    fn timeout() -> Self {
        Self::new(
            "engine_timeout",
            "engine não respondeu dentro do prazo",
            true,
        )
    }

    fn protocol(message: impl Into<String>) -> Self {
        Self::new("engine_protocol", message, false)
    }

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

pub async fn request(method: &str, params: Value) -> Result<Value, EngineError> {
    #[cfg(windows)]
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
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (method, params);
        Err(EngineError::unavailable(
            "pipe do engine disponível só no Windows",
        ))
    }
}

pub async fn queue_status_of_pipe() -> Result<QueueStatus, EngineError> {
    let status = request("status", json!({})).await?;
    queue_status_of(&status)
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
        repeat: text_field(status, "repeat"),
        quality_label: text_field(status, "quality_label"),
        quality_tier: text_field(status, "quality_tier"),
        source_title: status
            .get("source")
            .and_then(|source| source.get("title"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        error: text_field(status, "error"),
        buffering: status.get("buffering").and_then(Value::as_bool),
    })
}

pub fn track_ref(track_id: &str, body: &Value) -> TrackRef {
    let _ = body;
    TrackRef {
        track_id: track_id.to_owned(),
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
    QueueView {
        track_ids,
        index,
        shuffled: snapshot.get("shuffled").and_then(Value::as_bool),
        source_title: snapshot
            .get("source")
            .and_then(|source| source.get("title"))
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

pub fn catalog_of(results: &Value) -> CatalogResults {
    let tracks = results
        .get("tracks")
        .and_then(Value::as_array)
        .map(|entries| entries.iter().map(search_track).collect())
        .unwrap_or_default();
    CatalogResults { tracks }
}

pub fn library_of(results: &Value) -> LibraryResults {
    let tracks = results
        .get("items")
        .and_then(Value::as_array)
        .map(|entries| entries.iter().map(catalog_track).collect())
        .unwrap_or_default();
    LibraryResults { tracks }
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
        duration_ms: 0,
    }
}

fn catalog_track(item: &Value) -> TrackSummary {
    TrackSummary {
        track_id: item
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        title: item
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        artist_name: item
            .get("subtitle")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        duration_ms: item
            .get("duration_ms")
            .and_then(Value::as_u64)
            .unwrap_or_default(),
    }
}

#[cfg(windows)]
async fn pipe_request(method: &str, params: Value) -> Result<Value, EngineError> {
    use talune_engine_pipe::{Connector, PipeConnector};
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

    async fn exchange(
        connector: &PipeConnector,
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

    let connector = PipeConnector::new();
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
        assert_eq!(status.source_title.as_deref(), Some("Álbum"));
        assert_eq!(status.buffering, Some(false));
        let encoded = serde_json::to_value(&status).expect("json");
        assert!(encoded.get("bitPerfect").is_none());
        assert!(encoded.get("bit_perfect").is_none());
    }

    #[test]
    fn track_ref_echoes_only_the_requested_id() {
        let body = json!({
            "id": 99,
            "title": "Faixa",
            "artist": "Artista",
            "url": "descartada"
        });
        let dto = track_ref("99", &body);
        let encoded = serde_json::to_value(&dto).expect("json");
        assert_eq!(encoded, json!({"trackId": "99"}));
    }

    #[test]
    fn queue_view_stringifies_track_ids_and_keeps_shuffle_flag() {
        let view = queue_view_of(&json!({
            "tracks": [11, 12],
            "index": 1,
            "shuffled": true,
            "seed": 4,
            "source": {"kind": "playlist", "title": "Fila"}
        }));
        assert_eq!(view.track_ids, ["11", "12"]);
        assert_eq!(view.index, 1);
        assert_eq!(view.shuffled, Some(true));
        assert_eq!(view.source_title.as_deref(), Some("Fila"));
        let encoded = serde_json::to_value(&view).expect("json");
        assert!(encoded.get("seed").is_none());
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
    fn library_items_keep_duration_when_present() {
        let results = library_of(&json!({
            "items": [
                {"id": "7", "title": "Faixa", "subtitle": "Artista", "duration_ms": 200000}
            ],
            "total": 1
        }));
        assert_eq!(results.tracks.len(), 1);
        assert_eq!(results.tracks[0].duration_ms, 200000);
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
