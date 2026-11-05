use std::time::Duration;

use serde::Serialize;
use serde_json::{json, Value};
use talune_protocol::{playback_states, ProtocolVersion};

use super::commands::{AuthStatus, CatalogResults, LibraryResults, QueueStatus, TrackSummary};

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

pub async fn request(method: &str, params: Value) -> Result<Value, EngineError> {
    #[cfg(windows)]
    {
        pipe_request(method, params).await
    }
    #[cfg(not(windows))]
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
    })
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
