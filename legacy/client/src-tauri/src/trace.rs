use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};

pub const TRACE_ENV: &str = "TALUNE_TRACE";
const UI_KINDS: &[&str] = &["click", "nav", "error", "unhandledrejection", "invoke"];
const SECRET_MARKERS: &[&str] = &["token", "bearer", "http", "code="];
const MAX_TEXT_CHARS: usize = 120;
const MAX_KEY_CHARS: usize = 32;
const MAX_FIELDS: usize = 12;

static SINK: OnceLock<Option<Mutex<File>>> = OnceLock::new();

pub fn requested() -> bool {
    std::env::var(TRACE_ENV).is_ok_and(|value| value.trim() == "1")
}

pub fn init() {
    let sink = if requested() { open_sink() } else { None };
    let _ = SINK.set(sink);
}

pub fn enabled() -> bool {
    matches!(SINK.get(), Some(Some(_)))
}

pub fn ui_event(kind: &str, detail: Option<&Value>) {
    if !enabled() || !ui_kind_allowed(kind) {
        return;
    }
    let mut fields = sanitize(detail);
    fields.insert("event".to_owned(), Value::from(kind));
    record("ui", fields);
}

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
pub fn pipe_event(method: &str, params: &Value) {
    if !enabled() {
        return;
    }
    record("pipe", pipe_fields(method, params));
}

pub fn ui_kind_allowed(kind: &str) -> bool {
    UI_KINDS.contains(&kind)
}

pub fn looks_secret(text: &str) -> bool {
    let lower = text.to_lowercase();
    SECRET_MARKERS.iter().any(|marker| lower.contains(marker))
}

pub fn sanitize(detail: Option<&Value>) -> Map<String, Value> {
    let Some(Value::Object(object)) = detail else {
        return Map::new();
    };
    object
        .iter()
        .filter(|(key, _)| plain_key(key))
        .filter_map(|(key, value)| scalar(value).map(|value| (key.clone(), value)))
        .take(MAX_FIELDS)
        .collect()
}

#[cfg(any(windows, target_os = "macos", target_os = "linux", test))]
pub fn pipe_fields(method: &str, params: &Value) -> Map<String, Value> {
    let mut fields = Map::new();
    fields.insert("method".to_owned(), Value::from(method));
    if let Some(track_id) = params.get("track_id").and_then(Value::as_i64) {
        fields.insert("track_id".to_owned(), Value::from(track_id));
    }
    fields
}

pub fn entry(kind: &str, ts_ms: u64, fields: Map<String, Value>) -> Value {
    let mut line = fields;
    line.insert("ts_ms".to_owned(), Value::from(ts_ms));
    line.insert("kind".to_owned(), Value::from(kind));
    Value::Object(line)
}

pub fn file_name(epoch_secs: u64) -> String {
    let days = i64::try_from(epoch_secs / 86_400).unwrap_or_default();
    let rest = epoch_secs % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "trace-{year:04}{month:02}{day:02}-{:02}{:02}{:02}.jsonl",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}

fn record(kind: &str, fields: Map<String, Value>) {
    let Some(Some(sink)) = SINK.get() else {
        return;
    };
    let line = entry(kind, epoch_millis(), fields);
    let mut file = sink.lock().unwrap_or_else(|error| error.into_inner());
    let _ = writeln!(file, "{line}");
}

fn open_sink() -> Option<Mutex<File>> {
    let dir = trace_dir();
    if let Err(error) = fs::create_dir_all(&dir) {
        eprintln!("talune-client: trace: {error}");
        return None;
    }
    let path = dir.join(file_name(epoch_millis() / 1_000));
    match OpenOptions::new().create(true).append(true).open(&path) {
        Ok(file) => {
            eprintln!("talune-client: trace em {}", path.display());
            Some(Mutex::new(file))
        }
        Err(error) => {
            eprintln!("talune-client: trace: {error}");
            None
        }
    }
}

fn trace_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        macos_trace_dir(std::env::var_os("HOME"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("Talune")
            .join("trace")
    }
}

#[cfg(target_os = "macos")]
fn macos_trace_dir(home: Option<std::ffi::OsString>) -> PathBuf {
    let base = home
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_absolute());
    match base {
        Some(home) => home.join("Library").join("Application Support"),
        None => std::env::temp_dir(),
    }
    .join("Talune")
    .join("trace")
}

fn epoch_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or_default()
}

fn plain_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= MAX_KEY_CHARS
        && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !looks_secret(key)
}

fn scalar(value: &Value) -> Option<Value> {
    match value {
        Value::String(text) if !looks_secret(text) => Some(Value::from(
            text.chars().take(MAX_TEXT_CHARS).collect::<String>(),
        )),
        Value::Number(_) | Value::Bool(_) => Some(value.clone()),
        _ => None,
    }
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{entry, file_name, looks_secret, pipe_fields, sanitize, ui_kind_allowed};

    #[test]
    fn file_name_uses_utc_date_and_time() {
        assert_eq!(file_name(0), "trace-19700101-000000.jsonl");
        assert_eq!(file_name(1_794_111_566), "trace-20261108-041926.jsonl");
        assert_eq!(file_name(951_782_400), "trace-20000229-000000.jsonl");
    }

    #[test]
    fn secret_markers_are_case_insensitive() {
        assert!(looks_secret("Bearer abc"));
        assert!(looks_secret("https://example.test"));
        assert!(looks_secret("#/auth?code=123"));
        assert!(looks_secret("access_Token"));
        assert!(!looks_secret("Tocar"));
    }

    #[test]
    fn sanitize_keeps_plain_scalars_and_drops_secret_like_values() {
        let detail = json!({
            "label": "Tocar",
            "hash": "#/auth?code=abc",
            "message": "falhou em http://x",
            "ms": 12,
            "ok": true,
            "nested": {"a": 1},
            "list": [1],
            "token": "x",
            "bad key": "x",
        });
        let fields = sanitize(Some(&detail));
        assert_eq!(fields.get("label"), Some(&json!("Tocar")));
        assert_eq!(fields.get("ms"), Some(&json!(12)));
        assert_eq!(fields.get("ok"), Some(&json!(true)));
        for dropped in ["hash", "message", "nested", "list", "token", "bad key"] {
            assert!(!fields.contains_key(dropped), "{dropped}");
        }
    }

    #[test]
    fn sanitize_truncates_long_text_and_ignores_non_objects() {
        let long = "a".repeat(500);
        let fields = sanitize(Some(&json!({ "text": long })));
        assert_eq!(fields["text"].as_str().map(str::len), Some(120));
        assert!(sanitize(Some(&json!("solto"))).is_empty());
        assert!(sanitize(None).is_empty());
    }

    #[test]
    fn ui_kinds_are_a_closed_list() {
        for kind in ["click", "nav", "error", "unhandledrejection", "invoke"] {
            assert!(ui_kind_allowed(kind));
        }
        assert!(!ui_kind_allowed("keydown"));
    }

    #[test]
    fn pipe_fields_carry_method_and_only_the_track_id() {
        let fields = pipe_fields(
            "track.started",
            &json!({"track_id": 42, "title": "x", "url": "y"}),
        );
        assert_eq!(fields.len(), 2);
        assert_eq!(fields["method"], json!("track.started"));
        assert_eq!(fields["track_id"], json!(42));
    }

    #[test]
    fn entry_kind_and_timestamp_win_over_detail() {
        let mut fields = serde_json::Map::new();
        fields.insert("kind".to_owned(), json!("forjado"));
        let line = entry("ui", 7, fields);
        assert_eq!(line["kind"], json!("ui"));
        assert_eq!(line["ts_ms"], json!(7));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_trace_lives_in_application_support() {
        let home = std::ffi::OsString::from("/Users/talune");
        assert_eq!(
            super::macos_trace_dir(Some(home)),
            std::path::PathBuf::from("/Users/talune/Library/Application Support/Talune/trace")
        );
        assert!(super::macos_trace_dir(None).starts_with(std::env::temp_dir()));
    }
}
