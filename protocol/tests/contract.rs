use serde_json::json;
use talune_protocol::{
    error_codes, hello_capabilities, ok_response, Event, Hello, Message, Peer, ProtocolError,
    ProtocolVersion, Request, Response,
};

const FIXTURES: &[&str] = &[
    include_str!("../fixtures/hello-server.json"),
    include_str!("../fixtures/hello-client.json"),
    include_str!("../fixtures/request-search.json"),
    include_str!("../fixtures/response-ok.json"),
    include_str!("../fixtures/response-error.json"),
    include_str!("../fixtures/event-playback-state.json"),
];

#[test]
fn parses_every_fixture() {
    for fixture in FIXTURES {
        let message = Message::parse(fixture).expect("fixture inválida");
        let encoded = message.to_line().expect("serialização falhou");
        let decoded = Message::parse(&encoded).expect("roundtrip falhou");
        assert_eq!(message, decoded);
    }
}

#[test]
fn hello_negotiates_major_only() {
    let server = Message::parse(FIXTURES[0]).unwrap();
    let client = Message::parse(FIXTURES[1]).unwrap();
    let (Message::Hello(server), Message::Hello(client)) = (server, client) else {
        panic!("fixtures de hello inválidas");
    };
    assert!(server.accepts(&client));
    assert!(!server.accepts(&Hello {
        protocol: ProtocolVersion { major: 2, minor: 0 },
        ..client
    }));
}

#[test]
fn ignores_unknown_fields() {
    let line = r#"{"type":"event","method":"playback.state","params":{},"future":true}"#;
    let message = Message::parse(line).unwrap();
    assert!(matches!(message, Message::Event(_)));
}

#[test]
fn rejects_unknown_type() {
    let error = Message::parse(r#"{"type":"unknown"}"#).unwrap_err();
    assert_eq!(error.code, error_codes::INVALID_MESSAGE);
}

#[test]
fn response_requires_exactly_one_outcome() {
    let ok = Response::ok(1, json!({}));
    assert!(ok.is_valid());

    let error = Response::error(1, ProtocolError::new(error_codes::NOT_FOUND, "ausente"));
    assert!(error.is_valid());

    let neither = Response {
        id: 1,
        result: None,
        error: None,
    };
    assert!(!neither.is_valid());

    let both = Response {
        id: 1,
        result: Some(json!({})),
        error: Some(ProtocolError::new(error_codes::INTERNAL, "falha")),
    };
    assert!(!both.is_valid());
}

#[test]
fn response_accepts_null_result() {
    let message = Message::parse(r#"{"type":"response","id":9,"result":null}"#).unwrap();
    let Message::Response(response) = message else {
        panic!("resposta inválida");
    };
    assert!(response.is_valid());
    assert_eq!(response.result, Some(serde_json::Value::Null));
}

#[test]
fn builds_request_response_and_event() {
    let request = Message::Request(Request::new(7, "ping", json!({})));
    assert_eq!(
        request.to_line().unwrap(),
        r#"{"type":"request","id":7,"method":"ping","params":{}}"#
    );

    let response = ok_response(7, json!({"pong": true}));
    assert_eq!(
        response.to_line().unwrap(),
        r#"{"type":"response","id":7,"result":{"pong":true}}"#
    );

    let event = Message::Event(Event::new("queue.changed", json!({"size": 0})));
    assert_eq!(
        event.to_line().unwrap(),
        r#"{"type":"event","method":"queue.changed","params":{"size":0}}"#
    );
}

#[test]
fn hello_capabilities_are_stable() {
    assert_eq!(
        hello_capabilities(),
        json!(["playback", "library", "catalog", "lyrics", "events"])
    );
}

#[test]
fn hello_peer_keeps_optional_pid() {
    let hello = Hello::server(
        Peer {
            name: "taluned".into(),
            version: "0.1.0".into(),
            pid: None,
        },
        vec!["playback".into()],
    );
    let encoded = serde_json::to_string(&hello).unwrap();
    assert!(!encoded.contains("pid"));
}
