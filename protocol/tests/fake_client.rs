#![cfg(feature = "fake")]

use serde_json::json;
use talune_protocol::fake::FakeDaemon;
use talune_protocol::{error_codes, events, methods, Hello, Message, Peer, Request};

fn request(id: u64, method: &str, params: serde_json::Value) -> Message {
    Message::Request(Request::new(id, method, params))
}

#[test]
fn hello_then_ping_roundtrips() {
    let mut daemon = FakeDaemon::new();
    let hello = Message::Hello(Hello::client(Peer {
        name: "test".into(),
        version: "0.1.0".into(),
        pid: None,
    }));
    let messages = daemon.handle(hello);
    let Message::Hello(reply) = &messages[0] else {
        panic!("hello esperado");
    };
    assert!(reply.server.is_some());

    let messages = daemon.handle(request(1, methods::PING, json!({})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(response.result, Some(json!({"pong": true})));
    assert_eq!(response.method.as_deref(), Some(methods::PING));
}

#[test]
fn play_emits_sequenced_state_and_unknown_is_typed() {
    let mut daemon = FakeDaemon::new();
    let messages = daemon.handle(request(1, methods::PLAY, json!({"tracks": [1]})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(response.method.as_deref(), Some(methods::PLAY));
    let Message::Event(event) = messages.last().unwrap() else {
        panic!("event")
    };
    assert_eq!(event.method, events::PLAYBACK_STATE);
    assert_eq!(event.seq, Some(1));

    let messages = daemon.handle(request(2, methods::SETTINGS_GET, json!({"key": "theme"})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::UNSUPPORTED_METHOD
    );
    assert_eq!(response.method.as_deref(), Some(methods::SETTINGS_GET));
}

#[test]
fn volume_and_previous_stay_unsupported() {
    let mut daemon = FakeDaemon::new();
    for method in [methods::VOLUME_SET, methods::PREVIOUS] {
        let messages = daemon.handle(request(1, method, json!({})));
        let Message::Response(response) = &messages[0] else {
            panic!("response")
        };
        assert_eq!(
            response.error.as_ref().unwrap().code,
            error_codes::UNSUPPORTED_METHOD
        );
    }
}

#[test]
fn playback_transitions_increment_sequence() {
    let mut daemon = FakeDaemon::new();
    let mut sequences = Vec::new();
    for (id, method) in [
        (1, methods::PLAY),
        (2, methods::PAUSE),
        (3, methods::RESUME),
        (4, methods::STOP),
    ] {
        let params = if method == methods::PLAY {
            json!({"tracks": [1, 2]})
        } else {
            json!({})
        };
        let messages = daemon.handle(request(id, method, params));
        let Message::Event(event) = messages.last().unwrap() else {
            panic!("event")
        };
        sequences.push(event.seq.unwrap());
    }
    assert_eq!(sequences, vec![1, 2, 3, 4]);
}

#[test]
fn queue_set_and_get_roundtrip() {
    let mut daemon = FakeDaemon::new();
    let messages = daemon.handle(request(
        1,
        methods::QUEUE_SET,
        json!({"tracks": [10, 20], "index": 1}),
    ));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert!(response.error.is_none());

    let messages = daemon.handle(request(2, methods::QUEUE_GET, json!({})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(
        response.result,
        Some(json!({"tracks": [10, 20], "index": 1}))
    );
}

#[test]
fn status_reports_last_sequence_and_track() {
    let mut daemon = FakeDaemon::new();
    daemon.handle(request(1, methods::PLAY, json!({"tracks": [7]})));
    let messages = daemon.handle(request(2, methods::STATUS, json!({})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    let result = response.result.as_ref().unwrap();
    assert_eq!(result["track_id"], 7);
    assert_eq!(result["seq"], 1);
}

#[test]
fn invalid_play_is_typed_invalid_request() {
    let mut daemon = FakeDaemon::new();
    let messages = daemon.handle(request(1, methods::PLAY, json!({"tracks": []})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::INVALID_REQUEST
    );
}

fn auth_event_state(message: &Message) -> (String, u64) {
    let Message::Event(event) = message else {
        panic!("event")
    };
    assert_eq!(event.method, events::AUTH_CHANGED);
    (
        event.params["state"].as_str().unwrap().to_owned(),
        event.seq.unwrap(),
    )
}

fn result_of(message: &Message) -> serde_json::Value {
    let Message::Response(response) = message else {
        panic!("response")
    };
    assert!(response.error.is_none());
    response.result.clone().unwrap()
}

#[test]
fn login_is_pending_idempotent_and_completes() {
    let mut daemon = FakeDaemon::new();
    let first = daemon.handle(request(1, methods::AUTH_LOGIN, json!({})));
    let challenge = result_of(&first[0]);
    assert_eq!(challenge["flow"], "device");
    assert!(challenge.get("device_code").is_none());
    assert_eq!(auth_event_state(&first[1]), ("pending".to_owned(), 1));

    let again = daemon.handle(request(2, methods::AUTH_LOGIN, json!({"flow": "device"})));
    assert_eq!(again.len(), 1);
    assert_eq!(result_of(&again[0]), challenge);

    let status = daemon.handle(request(3, methods::AUTH_STATUS, json!({})));
    let status = result_of(&status[0]);
    assert_eq!(status["logged_in"], false);
    assert_eq!(status["pending"], true);

    let done = daemon.complete_login();
    assert_eq!(auth_event_state(&done[0]), ("logged_in".to_owned(), 2));
    let status = daemon.handle(request(4, methods::AUTH_STATUS, json!({})));
    let status = result_of(&status[0]);
    assert_eq!(status["logged_in"], true);
    assert!(status.get("pending").is_none());
    assert!(daemon.complete_login().is_empty());
}

#[test]
fn login_failure_reports_reason_and_clears_pending() {
    let mut daemon = FakeDaemon::new();
    daemon.handle(request(1, methods::AUTH_LOGIN, json!({})));
    let failed = daemon.fail_login("expired");
    let Message::Event(event) = &failed[0] else {
        panic!("event")
    };
    assert_eq!(event.params["state"], "failed");
    assert_eq!(event.params["reason"], "expired");
    assert_eq!(event.params["login_id"], "login-0001");
    let status = daemon.handle(request(2, methods::AUTH_STATUS, json!({})));
    assert!(result_of(&status[0]).get("pending").is_none());
    assert!(daemon.fail_login("expired").is_empty());
}

#[test]
fn logout_is_idempotent_and_cancels_pending_login() {
    let mut daemon = FakeDaemon::new();
    let idle = daemon.handle(request(1, methods::AUTH_LOGOUT, json!({})));
    assert_eq!(idle.len(), 1);

    daemon.handle(request(2, methods::AUTH_LOGIN, json!({})));
    let cancelled = daemon.handle(request(3, methods::AUTH_LOGOUT, json!({})));
    assert_eq!(cancelled.len(), 2);
    assert_eq!(auth_event_state(&cancelled[1]).0, "logged_out");

    daemon.handle(request(4, methods::AUTH_LOGIN, json!({})));
    daemon.complete_login();
    let out = daemon.handle(request(5, methods::AUTH_LOGOUT, json!({})));
    assert_eq!(auth_event_state(&out[1]).0, "logged_out");
    let again = daemon.handle(request(6, methods::AUTH_LOGOUT, json!({})));
    assert_eq!(again.len(), 1);
}

#[test]
fn unknown_login_flow_is_unsupported_capability() {
    let mut daemon = FakeDaemon::new();
    let messages = daemon.handle(request(1, methods::AUTH_LOGIN, json!({"flow": "external"})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::UNSUPPORTED_CAPABILITY
    );
    assert_eq!(messages.len(), 1);
}
