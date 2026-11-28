use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const PROTOCOL_MAJOR: u16 = 1;
pub const PROTOCOL_MINOR: u16 = 12;
pub const MAX_FRAME_BYTES: usize = 8 * 1024 * 1024;

pub mod capabilities {
    pub const SESSION: &str = "session.v1";
    pub const SNAPSHOT: &str = "session.snapshot.v1";
    pub const RESYNC: &str = "session.resync.v1";
    pub const SUBSCRIBE: &str = "session.subscribe.v1";
    pub const SHUTDOWN: &str = "session.shutdown.v1";
}

pub const SERVER_CAPABILITIES: &[&str] = &[
    capabilities::SESSION,
    capabilities::SNAPSHOT,
    capabilities::RESYNC,
    capabilities::SUBSCRIBE,
    capabilities::SHUTDOWN,
];

pub mod methods {
    pub const PING: &str = "ping";
    pub const OPEN: &str = "session.open";
    pub const SUBSCRIBE: &str = "session.subscribe";
    pub const RESYNC: &str = "session.resync";
    pub const CLOSE: &str = "session.close";
}

pub mod events {
    pub const SHUTDOWN: &str = "session.shutdown";
}

pub mod errors {
    pub const INVALID_REQUEST: &str = "invalid_request";
    pub const UNSUPPORTED_METHOD: &str = "unsupported_method";
    pub const UNSUPPORTED_CAPABILITY: &str = "unsupported_capability";
    pub const INTERNAL: &str = "internal";
}

pub const FAMILIES: &[&str] = &[
    "playback", "track", "position", "queue", "device", "output", "auth", "error", "catalog",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolVersion {
    pub major: u16,
    pub minor: u16,
}

impl ProtocolVersion {
    pub fn current() -> Self {
        Self {
            major: PROTOCOL_MAJOR,
            minor: PROTOCOL_MINOR,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Peer {
    pub name: String,
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
            protocol: ProtocolVersion::current(),
            server: Some(peer),
            client: None,
            capabilities,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub id: u64,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Response {
    pub id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ProtocolError>,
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
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seq: Option<u64>,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

impl Event {
    pub fn with_seq(seq: u64, method: impl Into<String>, params: Value) -> Self {
        Self {
            seq: Some(seq),
            method: method.into(),
            params,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Message {
    Hello(Hello),
    Request(Request),
    Response(Response),
    Event(Event),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capability {
    family: String,
    version: u16,
}

impl Capability {
    pub fn parse(token: &str) -> Self {
        if let Some((family, version)) = token.rsplit_once(".v") {
            if !family.is_empty()
                && !version.is_empty()
                && version.chars().all(|character| character.is_ascii_digit())
            {
                if let Ok(version) = version.parse() {
                    return Self {
                        family: family.to_owned(),
                        version,
                    };
                }
            }
        }
        Self {
            family: token.to_owned(),
            version: 1,
        }
    }

    pub fn family(&self) -> &str {
        &self.family
    }

    pub fn version(&self) -> u16 {
        self.version
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Negotiated {
    values: Vec<String>,
    families: BTreeMap<String, u16>,
}

impl Negotiated {
    pub fn between(server: &[String], client: &[String]) -> Self {
        let advertised: BTreeMap<String, u16> = server
            .iter()
            .map(|token| {
                let capability = Capability::parse(token);
                (capability.family().to_owned(), capability.version())
            })
            .collect();
        let mut values = Vec::new();
        let mut families = BTreeMap::new();
        for token in client {
            let capability = Capability::parse(token);
            if advertised.get(capability.family()) == Some(&capability.version()) {
                families.insert(capability.family().to_owned(), capability.version());
                values.push(token.clone());
            }
        }
        Self { values, families }
    }

    pub fn supports(&self, family: &str) -> bool {
        self.families.contains_key(family)
    }

    pub fn advertised(&self) -> &[String] {
        &self.values
    }
}

pub fn family_of(method: &str) -> &str {
    method.split('.').next().unwrap_or(method)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server() -> Vec<String> {
        SERVER_CAPABILITIES
            .iter()
            .map(|capability| (*capability).to_owned())
            .collect()
    }

    #[test]
    fn parses_versioned_and_plain_capabilities() {
        assert_eq!(Capability::parse("session.v1").family(), "session");
        assert_eq!(Capability::parse("session.v1").version(), 1);
        assert_eq!(
            Capability::parse("session.snapshot.v2").family(),
            "session.snapshot"
        );
        assert_eq!(Capability::parse("session.snapshot.v2").version(), 2);
        assert_eq!(Capability::parse("playback").family(), "playback");
        assert_eq!(Capability::parse("playback").version(), 1);
    }

    #[test]
    fn negotiates_only_the_common_families_and_versions() {
        let client = vec![
            "session.v1".to_owned(),
            "session.resync.v2".to_owned(),
            "session.subscribe.v1".to_owned(),
        ];
        let negotiated = Negotiated::between(&server(), &client);
        assert!(negotiated.supports("session"));
        assert!(!negotiated.supports("session.resync"));
        assert!(negotiated.supports("session.subscribe"));
        assert_eq!(
            negotiated.advertised(),
            &["session.v1", "session.subscribe.v1"]
        );
    }

    #[test]
    fn a_legacy_client_does_not_negotiate_a_session() {
        let client = vec!["playback".to_owned(), "auth".to_owned()];
        let negotiated = Negotiated::between(&server(), &client);
        assert!(!negotiated.supports("session"));
        assert!(negotiated.advertised().is_empty());
    }

    #[test]
    fn event_family_is_the_prefix_before_the_first_dot() {
        assert_eq!(family_of("playback.state"), "playback");
        assert_eq!(family_of("position"), "position");
        assert_eq!(family_of("session.shutdown"), "session");
    }

    #[test]
    fn messages_round_trip_through_the_wire_shape() {
        let message = Message::Event(Event::with_seq(
            9,
            "playback.state",
            serde_json::json!({"status": "Playing"}),
        ));
        let line = serde_json::to_string(&message).expect("linha");
        assert!(line.contains("\"type\":\"event\""));
        assert_eq!(
            serde_json::from_str::<Message>(&line).expect("mensagem"),
            message
        );
    }
}
