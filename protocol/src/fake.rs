use serde_json::{json, Value};

use crate::payloads::{AudioFormat, DeviceInfo, FinishedTrack, StatusSnapshot};
use crate::{
    capabilities, error_codes, events, methods, playback_states, repeat_modes, Event, Hello,
    Message, Peer, ProtocolError, Request, Response,
};

pub struct FakeDaemon {
    status: StatusSnapshot,
    queue: Vec<i64>,
    index: usize,
    next_seq: u64,
    last_seq: u64,
}

impl Default for FakeDaemon {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeDaemon {
    pub fn new() -> Self {
        Self {
            status: StatusSnapshot {
                status: playback_states::STOPPED.into(),
                track_id: None,
                index: 0,
                position_ms: 0,
                duration_ms: 0,
                format: AudioFormat::default(),
                device: None,
                bit_perfect: false,
                autoplay: false,
                repeat: repeat_modes::OFF.into(),
                volume: 1.0,
                error: None,
                finished: Vec::<FinishedTrack>::new(),
                device_id: None,
                mode: None,
                fallback_reason: None,
                buffering: None,
                seq: None,
            },
            queue: Vec::new(),
            index: 0,
            next_seq: 1,
            last_seq: 0,
        }
    }

    pub fn handle(&mut self, message: Message) -> Vec<Message> {
        match message {
            Message::Hello(_) => vec![Message::Hello(Hello::server(
                Peer {
                    name: "talune-fake".into(),
                    version: env!("CARGO_PKG_VERSION").into(),
                    pid: None,
                },
                capabilities::ALL
                    .iter()
                    .map(|value| (*value).to_owned())
                    .collect(),
            ))],
            Message::Request(request) => self.request(request),
            Message::Response(_) | Message::Event(_) => Vec::new(),
        }
    }

    fn request(&mut self, request: Request) -> Vec<Message> {
        let id = request.id;
        let method = request.method.clone();
        match method.as_str() {
            methods::PING => vec![ok(&method, id, json!({"pong": true}))],
            methods::STATUS => {
                let mut snapshot = self.status.clone();
                snapshot.seq = Some(self.last_seq);
                vec![ok(&method, id, to_value(&snapshot))]
            }
            methods::PLAY => self.play(id, request.params),
            methods::PAUSE => {
                self.status.status = playback_states::PAUSED.into();
                self.transition(&method, id)
            }
            methods::RESUME => {
                self.status.status = playback_states::PLAYING.into();
                self.transition(&method, id)
            }
            methods::STOP => {
                self.status.status = playback_states::STOPPED.into();
                self.status.track_id = None;
                self.transition(&method, id)
            }
            methods::QUEUE_GET => vec![ok(&method, id, self.queue_value())],
            methods::QUEUE_SET => self.queue_set(&method, id, request.params),
            methods::DEVICES_LIST => vec![ok(
                &method,
                id,
                to_value(&[DeviceInfo {
                    id: "builtin".into(),
                    name: "Built-in Output".into(),
                    is_default: true,
                }]),
            )],
            methods::DEVICE_SELECT | methods::EXCLUSIVE_SET => vec![ok(&method, id, json!({}))],
            methods::CACHE_STATS => vec![ok(
                &method,
                id,
                json!({
                    "files": 0,
                    "bytes": 0,
                    "max_bytes": 0,
                    "oldest": null,
                    "newest": null
                }),
            )],
            _ => vec![error(
                &method,
                id,
                error_codes::UNSUPPORTED_METHOD,
                "método não suportado",
            )],
        }
    }

    fn play(&mut self, id: u64, params: Value) -> Vec<Message> {
        let Some(tracks) = parse_tracks(&params) else {
            return vec![error(
                methods::PLAY,
                id,
                error_codes::INVALID_REQUEST,
                "tracks inválido",
            )];
        };
        if tracks.is_empty() {
            return vec![error(
                methods::PLAY,
                id,
                error_codes::INVALID_REQUEST,
                "fila vazia",
            )];
        }
        self.queue = tracks;
        self.index = 0;
        self.status.status = playback_states::PLAYING.into();
        self.status.track_id = self.queue.first().copied();
        self.status.position_ms = 0;
        self.transition(methods::PLAY, id)
    }

    fn queue_set(&mut self, method: &str, id: u64, params: Value) -> Vec<Message> {
        let Some(tracks) = parse_tracks(&params) else {
            return vec![error(
                method,
                id,
                error_codes::INVALID_REQUEST,
                "tracks inválido",
            )];
        };
        let Some(index) = params.get("index").and_then(Value::as_u64) else {
            return vec![error(
                method,
                id,
                error_codes::INVALID_REQUEST,
                "index inválido",
            )];
        };
        if index as usize > tracks.len() {
            return vec![error(
                method,
                id,
                error_codes::INVALID_REQUEST,
                "index fora da fila",
            )];
        }
        self.queue = tracks;
        self.index = index as usize;
        self.status.index = self.index;
        self.status.track_id = self.queue.get(self.index).copied();
        vec![ok(method, id, json!({}))]
    }

    fn transition(&mut self, method: &str, id: u64) -> Vec<Message> {
        let response = ok(method, id, json!({}));
        let event = self.event(
            events::PLAYBACK_STATE,
            json!({"status": self.status.status.clone()}),
        );
        vec![response, event]
    }

    fn event(&mut self, method: &str, params: Value) -> Message {
        let seq = self.next_seq;
        self.next_seq += 1;
        self.last_seq = seq;
        Message::Event(Event::with_seq(seq, method, params))
    }

    fn queue_value(&self) -> Value {
        json!({"tracks": self.queue, "index": self.index})
    }
}

fn parse_tracks(params: &Value) -> Option<Vec<i64>> {
    params
        .get("tracks")?
        .as_array()?
        .iter()
        .map(Value::as_i64)
        .collect()
}

fn ok(method: &str, id: u64, result: Value) -> Message {
    Message::Response(Response::ok_for(method, id, result))
}

fn error(method: &str, id: u64, code: &str, message: &str) -> Message {
    Message::Response(Response::error_for(
        method,
        id,
        ProtocolError::new(code, message),
    ))
}

fn to_value<T: serde::Serialize>(value: &T) -> Value {
    serde_json::to_value(value).unwrap_or(Value::Null)
}
