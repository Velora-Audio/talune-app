#![cfg(feature = "fake")]

use serde_json::json;
use talune_protocol::fake::FakeDaemon;
use talune_protocol::{error_codes, events, methods, Hello, Message, Peer, Request};

fn request(id: u64, method: &str, params: serde_json::Value) -> Message {
    Message::Request(Request::new(id, method, params))
}

#[test]
fn library_query_pages_and_rejects_unknown_kinds() {
    let mut daemon = FakeDaemon::new();
    let messages = daemon.handle(request(
        1,
        methods::LIBRARY_QUERY,
        json!({"kind": "albums", "limit": 1, "offset": 1, "sort": "alphabetical"}),
    ));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(response.method.as_deref(), Some(methods::LIBRARY_QUERY));
    let result: talune_protocol::payloads::LibraryQueryResult =
        serde_json::from_value(response.result.clone().unwrap()).unwrap();
    assert_eq!(result.total, 2);
    assert_eq!(result.items.len(), 1);
    assert_eq!(result.items[0].item_type, "album");

    for params in [
        json!({"kind": "future"}),
        json!({"kind": "albums", "limit": 0}),
        json!({"kind": "albums", "limit": 101}),
    ] {
        let messages = daemon.handle(request(2, methods::LIBRARY_QUERY, params));
        let Message::Response(response) = &messages[0] else {
            panic!("response")
        };
        assert_eq!(
            response.error.as_ref().map(|error| error.code.as_str()),
            Some(error_codes::INVALID_REQUEST)
        );
    }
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
fn volume_set_updates_snapshot_and_previous_stays_unsupported() {
    let mut daemon = FakeDaemon::new();
    let messages = daemon.handle(request(
        1,
        methods::VOLUME_SET,
        json!({"volume": 0.5, "force": true}),
    ));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert!(response.error.is_none());

    let messages = daemon.handle(request(2, methods::STATUS, json!({})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    let snapshot: talune_protocol::payloads::StatusSnapshot =
        serde_json::from_value(response.result.clone().unwrap()).unwrap();
    assert_eq!(snapshot.volume, 0.5);
    assert_eq!(snapshot.volume_forced, Some(true));

    let messages = daemon.handle(request(3, methods::VOLUME_SET, json!({})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::INVALID_REQUEST
    );

    let messages = daemon.handle(request(4, methods::PREVIOUS, json!({})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::UNSUPPORTED_METHOD
    );
}

#[test]
fn quality_set_accepts_alias_and_rejects_unknown() {
    let mut daemon = FakeDaemon::new();
    let messages = daemon.handle(request(1, methods::PLAY, json!({"tracks": [1]})));
    assert!(matches!(messages[0], Message::Response(_)));
    let messages = daemon.handle(request(
        2,
        methods::QUALITY_SET,
        json!({"quality": "HI_RES"}),
    ));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert!(response.error.is_none());
    let Message::Event(event) = messages.last().unwrap() else {
        panic!("event")
    };
    assert_eq!(event.method, events::TRACK_STARTED);

    let messages = daemon.handle(request(3, methods::QUALITY_SET, json!({"quality": "MEGA"})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::INVALID_REQUEST
    );

    let messages = daemon.handle(request(4, methods::STATUS, json!({})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    let snapshot: talune_protocol::payloads::StatusSnapshot =
        serde_json::from_value(response.result.clone().unwrap()).unwrap();
    assert_eq!(snapshot.quality_tier.as_deref(), Some("hi_res"));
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
        json!({"tracks": [10, 20], "index": 1, "source": {"kind": "search", "title": "Busca"}}),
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
        Some(json!({
            "tracks": [10, 20],
            "index": 1,
            "shuffled": false,
            "source": {"kind": "search", "title": "Busca"}
        }))
    );
}

#[test]
fn queue_shuffle_is_deterministic_and_unshuffle_restores() {
    let mut daemon = FakeDaemon::new();
    daemon.handle(request(
        1,
        methods::QUEUE_SET,
        json!({"tracks": [1, 2, 3, 4], "index": 0}),
    ));
    let messages = daemon.handle(request(2, methods::QUEUE_SHUFFLE, json!({"seed": 7})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    let result: talune_protocol::payloads::QueueShuffleResult =
        serde_json::from_value(response.result.clone().unwrap()).unwrap();
    assert_eq!(result.tracks.first(), Some(&1));
    assert_eq!(result.index, 0);
    assert_eq!(result.seed, 7);
    assert!(result.shuffled);

    let messages = daemon.handle(request(3, methods::QUEUE_SHUFFLE, json!({"seed": 7})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(
        response.result.clone().unwrap()["tracks"],
        json!(result.tracks)
    );

    let messages = daemon.handle(request(4, methods::QUEUE_UNSHUFFLE, json!({})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(
        response.result,
        Some(json!({"tracks": [1, 2, 3, 4], "index": 0, "seed": null, "shuffled": false}))
    );
}

#[test]
fn repeat_set_updates_status_and_emits_state() {
    let mut daemon = FakeDaemon::new();
    let messages = daemon.handle(request(1, methods::REPEAT_SET, json!({"mode": "All"})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(response.method.as_deref(), Some(methods::REPEAT_SET));
    assert!(response.error.is_none());
    let Message::Event(event) = &messages[1] else {
        panic!("event")
    };
    assert_eq!(event.method, events::PLAYBACK_STATE);
    assert_eq!(event.params["repeat"], "All");

    let status = daemon.handle(request(2, methods::STATUS, json!({})));
    let Message::Response(response) = &status[0] else {
        panic!("response")
    };
    assert_eq!(
        response.result.as_ref().unwrap()["repeat"],
        serde_json::Value::from("All")
    );

    for (id, mode) in [
        (3, json!("off")),
        (4, json!("Shuffle")),
        (5, json!(1)),
        (7, json!(null)),
    ] {
        let messages = daemon.handle(request(id, methods::REPEAT_SET, json!({"mode": mode})));
        let Message::Response(response) = &messages[0] else {
            panic!("response")
        };
        assert_eq!(
            response.error.as_ref().unwrap().code,
            error_codes::INVALID_REQUEST
        );
    }
    let missing = daemon.handle(request(6, methods::REPEAT_SET, json!({})));
    let Message::Response(response) = &missing[0] else {
        panic!("response")
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::INVALID_REQUEST
    );
    let status = daemon.handle(request(6, methods::STATUS, json!({})));
    let Message::Response(response) = &status[0] else {
        panic!("response")
    };
    assert_eq!(
        response.result.as_ref().unwrap()["repeat"],
        serde_json::Value::from("All")
    );
}

#[test]
fn queue_shuffle_with_scope_resolves_a_fixed_item_and_echoes_source() {
    let mut daemon = FakeDaemon::new();
    let messages = daemon.handle(request(
        1,
        methods::QUEUE_SHUFFLE,
        json!({"scope": {"kind": "albums"}}),
    ));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert!(response.error.is_none());
    let result: talune_protocol::payloads::QueueShuffleResult =
        serde_json::from_value(response.result.clone().unwrap()).unwrap();
    assert_eq!(result.tracks, vec![3001, 3002]);
    assert_eq!(result.index, 0);
    let source = result.source.clone().expect("source");
    assert_eq!(source.item_id.as_deref(), Some("2001"));

    let messages = daemon.handle(request(2, methods::QUEUE_GET, json!({})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    let queued: talune_protocol::payloads::QueueSnapshot =
        serde_json::from_value(response.result.clone().unwrap()).unwrap();
    assert_eq!(queued.source, result.source);
    assert_eq!(queued.tracks, result.tracks);

    let messages = daemon.handle(request(
        3,
        methods::QUEUE_SHUFFLE,
        json!({"scope": {"kind": "mixes"}}),
    ));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::INVALID_REQUEST
    );
}

#[test]
fn queue_shuffle_with_private_scope_needs_a_session() {
    let mut daemon = FakeDaemon::new();
    let messages = daemon.handle(request(
        1,
        methods::QUEUE_SHUFFLE,
        json!({"scope": {"kind": "playlists"}}),
    ));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::UNAUTHORIZED
    );
}

#[test]
fn queue_shuffle_scope_container_is_fixed_and_validated() {
    let mut daemon = FakeDaemon::new();
    let messages = daemon.handle(request(
        1,
        methods::QUEUE_SHUFFLE,
        json!({"seed": 3, "scope": {"kind": "artists", "seed": 9, "container": 1001}}),
    ));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert!(response.error.is_none());
    let result: talune_protocol::payloads::QueueShuffleResult =
        serde_json::from_value(response.result.clone().unwrap()).unwrap();
    let source = result.source.expect("source");
    assert_eq!(source.item_id.as_deref(), Some("1001"));

    let messages = daemon.handle(request(2, methods::QUEUE_GET, json!({})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    let queued: talune_protocol::payloads::QueueSnapshot =
        serde_json::from_value(response.result.clone().unwrap()).unwrap();
    let scope = queued.scope.expect("scope");
    assert_eq!(scope.kind, "artists");
    assert_eq!(scope.container, Some(1001));

    for params in [
        json!({"scope": {"kind": "artists", "container": 9999}}),
        json!({"scope": {"kind": "tracks", "container": 1001}}),
    ] {
        let messages = daemon.handle(request(3, methods::QUEUE_SHUFFLE, params));
        let Message::Response(response) = &messages[0] else {
            panic!("response")
        };
        assert!(response.error.is_some());
    }

    let messages = daemon.handle(request(
        4,
        methods::QUEUE_SHUFFLE,
        json!({"scope": {"kind": "artists", "container": 9999}}),
    ));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::NOT_FOUND
    );
    let messages = daemon.handle(request(
        5,
        methods::QUEUE_SHUFFLE,
        json!({"scope": {"kind": "tracks", "container": 1001}}),
    ));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::INVALID_REQUEST
    );
}

#[test]
fn play_with_scope_accepts_an_empty_track_list() {
    let mut daemon = FakeDaemon::new();
    let messages = daemon.handle(request(
        9,
        methods::PLAY,
        json!({"tracks": [], "scope": {"kind": "albums", "container": 2001}}),
    ));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert!(response.error.is_none());

    let messages = daemon.handle(request(10, methods::QUEUE_GET, json!({})));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    let queued: talune_protocol::payloads::QueueSnapshot =
        serde_json::from_value(response.result.clone().unwrap()).unwrap();
    assert_eq!(queued.tracks, vec![3001, 3002]);
    let source = queued.source.expect("source");
    assert_eq!(source.item_id.as_deref(), Some("2001"));
    let scope = queued.scope.expect("scope");
    assert_eq!(scope.kind, "albums");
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
    let messages = daemon.handle(request(
        1,
        methods::AUTH_LOGIN,
        json!({"flow": "carrier_pigeon"}),
    ));
    let Message::Response(response) = &messages[0] else {
        panic!("response")
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::UNSUPPORTED_CAPABILITY
    );
    assert_eq!(messages.len(), 1);
}

#[test]
fn external_login_returns_a_pkce_url_and_completes_with_the_callback() {
    let mut daemon = FakeDaemon::new();
    let login = daemon.handle(request(1, methods::AUTH_LOGIN, json!({"flow": "external"})));
    let challenge = result_of(&login[0]);
    assert_eq!(challenge["flow"], "external");
    assert_eq!(challenge["user_code"], "");
    assert_eq!(challenge["interval"], 0);
    assert_eq!(challenge["expires_in"], 300);
    let url = challenge["verification_uri"].as_str().unwrap();
    assert!(url.starts_with("https://"));
    assert!(url.contains("code_challenge_method=S256"));
    assert!(url.contains("state="));
    assert!(!url.contains("code_verifier"));
    assert_eq!(auth_event_state(&login[1]), ("pending".to_owned(), 1));

    let done = daemon.handle(request(
        2,
        methods::AUTH_COMPLETE,
        json!({
            "login_id": challenge["login_id"],
            "callback_url": "https://127.0.0.1:8788/callback?code=fixture-code&state=fixture-state"
        }),
    ));
    assert_eq!(result_of(&done[0])["logged_in"], true);
    assert_eq!(auth_event_state(&done[1]), ("logged_in".to_owned(), 2));
    let again = daemon.handle(request(
        3,
        methods::AUTH_COMPLETE,
        json!({
            "login_id": challenge["login_id"],
            "callback_url": "https://127.0.0.1:8788/callback?code=fixture-code&state=fixture-state"
        }),
    ));
    let Message::Response(response) = &again[0] else {
        panic!("response")
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::INVALID_REQUEST
    );
    assert_eq!(again.len(), 1);
}

#[test]
fn complete_rejects_unknown_login_and_empty_callback() {
    let mut daemon = FakeDaemon::new();
    daemon.handle(request(1, methods::AUTH_LOGIN, json!({"flow": "external"})));
    let unknown = daemon.handle(request(
        2,
        methods::AUTH_COMPLETE,
        json!({"login_id": "login-9999", "callback_url": "https://127.0.0.1/callback?code=x"}),
    ));
    let Message::Response(response) = &unknown[0] else {
        panic!("response")
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::INVALID_REQUEST
    );
    let empty = daemon.handle(request(
        3,
        methods::AUTH_COMPLETE,
        json!({"login_id": "login-0001", "callback_url": ""}),
    ));
    let Message::Response(response) = &empty[0] else {
        panic!("response")
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::INVALID_REQUEST
    );
    assert_eq!(empty.len(), 1);
}

#[test]
fn complete_maps_denied_callback_to_a_failed_event() {
    let mut daemon = FakeDaemon::new();
    let login = daemon.handle(request(1, methods::AUTH_LOGIN, json!({"flow": "external"})));
    let challenge = result_of(&login[0]);
    let denied = daemon.handle(request(
        2,
        methods::AUTH_COMPLETE,
        json!({
            "login_id": challenge["login_id"],
            "callback_url": "https://127.0.0.1:8788/callback?error=access_denied&state=fixture-state"
        }),
    ));
    assert_eq!(denied.len(), 2);
    let Message::Event(event) = &denied[1] else {
        panic!("event")
    };
    assert_eq!(event.params["state"], "failed");
    assert_eq!(event.params["reason"], "denied");
}

fn fixture_request_params(text: &str) -> serde_json::Value {
    let Message::Request(request) = Message::parse(text).unwrap() else {
        panic!("fixture não é request");
    };
    request.params
}

fn fixture_result(text: &str) -> serde_json::Value {
    let Message::Response(response) = Message::parse(text).unwrap() else {
        panic!("fixture não é resposta");
    };
    response.result.expect("fixture sem result")
}

fn error_of(message: &Message) -> talune_protocol::ProtocolError {
    let Message::Response(response) = message else {
        panic!("response")
    };
    assert!(response.result.is_none());
    response.error.clone().expect("erro esperado")
}

fn logged_in_daemon() -> FakeDaemon {
    let mut daemon = FakeDaemon::new();
    daemon.handle(request(1, methods::AUTH_LOGIN, json!({})));
    daemon.complete_login();
    daemon
}

fn only(messages: Vec<Message>) -> Message {
    assert_eq!(messages.len(), 1, "catalog.* não emite evento");
    messages.into_iter().next().unwrap()
}

#[test]
fn hello_advertises_catalog_capabilities() {
    let mut daemon = FakeDaemon::new();
    let messages = daemon.handle(Message::Hello(Hello::client(Peer {
        name: "test".into(),
        version: "0.1.0".into(),
        pid: None,
    })));
    let Message::Hello(reply) = &messages[0] else {
        panic!("hello esperado");
    };
    assert!(reply
        .capabilities
        .iter()
        .any(|name| name == "catalog.browse"));
    assert!(reply
        .capabilities
        .iter()
        .any(|name| name == "catalog.guest"));
}

#[test]
fn guest_home_matches_fixture_without_login() {
    let mut daemon = FakeDaemon::new();
    let params = fixture_request_params(include_str!("../fixtures/requests/catalog.home.json"));
    let message = only(daemon.handle(request(1, methods::CATALOG_HOME, params)));
    let Message::Response(response) = &message else {
        panic!("response")
    };
    assert_eq!(response.method.as_deref(), Some(methods::CATALOG_HOME));
    assert_eq!(
        result_of(&message),
        fixture_result(include_str!("../fixtures/responses/catalog.home.json"))
    );
}

#[test]
fn home_without_params_serves_guest() {
    let mut daemon = FakeDaemon::new();
    for params in [serde_json::Value::Null, json!({})] {
        let message = only(daemon.handle(request(1, methods::CATALOG_HOME, params)));
        assert_eq!(result_of(&message)["audience"], "guest");
    }
}

#[test]
fn home_echoes_the_seed_it_receives() {
    let mut daemon = FakeDaemon::new();
    let message = only(daemon.handle(request(
        1,
        methods::CATALOG_HOME,
        json!({"seed": "seed-9999"}),
    )));
    assert_eq!(result_of(&message)["seed"], "seed-9999");
}

#[test]
fn home_switches_to_user_audience_after_login() {
    let mut daemon = logged_in_daemon();
    let message = only(daemon.handle(request(2, methods::CATALOG_HOME, json!({}))));
    assert_eq!(
        result_of(&message),
        fixture_result(include_str!("../fixtures/responses/catalog.home.user.json"))
    );
    daemon.handle(request(3, methods::AUTH_LOGOUT, json!({})));
    let message = only(daemon.handle(request(4, methods::CATALOG_HOME, json!({}))));
    assert_eq!(result_of(&message)["audience"], "guest");
}

#[test]
fn details_match_fixtures_without_login() {
    let mut daemon = FakeDaemon::new();
    for (method, request_fixture, response_fixture) in [
        (
            methods::CATALOG_ARTIST,
            include_str!("../fixtures/requests/catalog.artist.json"),
            include_str!("../fixtures/responses/catalog.artist.json"),
        ),
        (
            methods::CATALOG_ALBUM,
            include_str!("../fixtures/requests/catalog.album.json"),
            include_str!("../fixtures/responses/catalog.album.json"),
        ),
        (
            methods::CATALOG_PLAYLIST,
            include_str!("../fixtures/requests/catalog.playlist.json"),
            include_str!("../fixtures/responses/catalog.playlist.json"),
        ),
    ] {
        let params = fixture_request_params(request_fixture);
        let message = only(daemon.handle(request(1, method, params)));
        assert_eq!(result_of(&message), fixture_result(response_fixture));
    }
}

#[test]
fn private_playlist_needs_a_session() {
    let mut daemon = FakeDaemon::new();
    let message = only(daemon.handle(request(
        1,
        methods::CATALOG_PLAYLIST,
        json!({"id": "p-private"}),
    )));
    let error = error_of(&message);
    assert_eq!(error.code, error_codes::UNAUTHORIZED);
    assert!(error.retryable);

    let mut daemon = logged_in_daemon();
    let message = only(daemon.handle(request(
        2,
        methods::CATALOG_PLAYLIST,
        json!({"id": "p-private"}),
    )));
    let page = result_of(&message);
    assert_eq!(page["item"]["id"], "p-private");
    assert_eq!(page["audience"], "user");
}

#[test]
fn unknown_entity_is_not_found() {
    let mut daemon = FakeDaemon::new();
    for method in [
        methods::CATALOG_ARTIST,
        methods::CATALOG_ALBUM,
        methods::CATALOG_PLAYLIST,
    ] {
        let message = only(daemon.handle(request(1, method, json!({"id": "nope"}))));
        let error = error_of(&message);
        assert_eq!(error.code, error_codes::NOT_FOUND);
        assert!(!error.retryable);
    }
}

#[test]
fn known_artist_without_content_has_no_sections() {
    let mut daemon = FakeDaemon::new();
    let message = only(daemon.handle(request(1, methods::CATALOG_ARTIST, json!({"id": "1002"}))));
    let page = result_of(&message);
    assert_eq!(page["item"]["title"], "Artista Beta");
    assert_eq!(page["sections"], json!([]));
}

#[test]
fn more_continues_the_popular_section() {
    let mut daemon = FakeDaemon::new();
    let params = fixture_request_params(include_str!("../fixtures/requests/catalog.more.json"));
    let message = only(daemon.handle(request(1, methods::CATALOG_MORE, params)));
    assert_eq!(
        result_of(&message),
        fixture_result(include_str!("../fixtures/responses/catalog.more.json"))
    );
}

#[test]
fn more_with_unknown_or_empty_cursor_is_invalid_request() {
    let mut daemon = FakeDaemon::new();
    for cursor in ["expired", ""] {
        let message =
            only(daemon.handle(request(1, methods::CATALOG_MORE, json!({"cursor": cursor}))));
        let error = error_of(&message);
        assert_eq!(error.code, error_codes::INVALID_REQUEST);
        assert!(!error.retryable);
    }
    let message = only(daemon.handle(request(2, methods::CATALOG_MORE, json!({}))));
    assert_eq!(error_of(&message).code, error_codes::INVALID_REQUEST);
}

#[test]
fn limit_outside_the_range_is_invalid_request() {
    let mut daemon = FakeDaemon::new();
    for limit in [0, 101] {
        let home = only(daemon.handle(request(1, methods::CATALOG_HOME, json!({"limit": limit}))));
        assert_eq!(error_of(&home).code, error_codes::INVALID_REQUEST);
        let artist = only(daemon.handle(request(
            2,
            methods::CATALOG_ARTIST,
            json!({"id": "1001", "limit": limit}),
        )));
        assert_eq!(error_of(&artist).code, error_codes::INVALID_REQUEST);
        let more = only(daemon.handle(request(
            3,
            methods::CATALOG_MORE,
            json!({"cursor": "cur-popular-1", "limit": limit}),
        )));
        assert_eq!(error_of(&more).code, error_codes::INVALID_REQUEST);
    }
    for limit in [1, 100] {
        let home = only(daemon.handle(request(4, methods::CATALOG_HOME, json!({"limit": limit}))));
        assert!(result_of(&home).get("sections").is_some());
    }
}

#[test]
fn detail_without_id_is_invalid_request() {
    let mut daemon = FakeDaemon::new();
    for params in [json!({}), json!({"id": ""}), serde_json::Value::Null] {
        let message = only(daemon.handle(request(1, methods::CATALOG_ALBUM, params)));
        assert_eq!(error_of(&message).code, error_codes::INVALID_REQUEST);
    }
}

#[test]
fn catalog_does_not_change_playback_or_auth_state() {
    let mut daemon = FakeDaemon::new();
    daemon.handle(request(1, methods::CATALOG_HOME, json!({})));
    let status = only(daemon.handle(request(2, methods::AUTH_STATUS, json!({}))));
    assert_eq!(result_of(&status)["logged_in"], false);
    let status = only(daemon.handle(request(3, methods::STATUS, json!({}))));
    assert_eq!(result_of(&status)["status"], "Stopped");
}

#[test]
fn catalog_track_ids_are_accepted_by_play() {
    let mut daemon = FakeDaemon::new();
    let message = only(daemon.handle(request(1, methods::CATALOG_ALBUM, json!({"id": "2001"}))));
    let page: talune_protocol::payloads::CatalogPage =
        serde_json::from_value(result_of(&message)).unwrap();
    let ids: Vec<i64> = page.sections[0]
        .items
        .iter()
        .filter(|item| item.is_available())
        .filter_map(|item| item.track_id())
        .collect();
    assert_eq!(ids, [3001, 3002]);
    let played = daemon.handle(request(2, methods::PLAY, json!({"tracks": ids})));
    assert!(matches!(&played[0], Message::Response(response) if response.error.is_none()));
}

#[test]
fn fake_daemon_auth_state_carries_profile_only_when_logged_in() {
    let mut daemon = FakeDaemon::new();
    let idle = only(daemon.handle(request(1, methods::AUTH_STATUS, json!({}))));
    assert!(result_of(&idle).get("profile").is_none());

    daemon.handle(request(2, methods::AUTH_LOGIN, json!({})));
    let done = daemon.complete_login();
    let Message::Event(event) = &done[0] else {
        panic!("event");
    };
    let changed: talune_protocol::payloads::AuthChanged =
        serde_json::from_value(event.params.clone()).unwrap();
    let profile = changed.auth.expect("auth").profile.expect("profile");
    assert_eq!(profile.username.as_deref(), Some("ouvinte42"));
    assert_eq!(profile.display_name.as_deref(), Some("Ouvinte Silva"));

    let status = only(daemon.handle(request(3, methods::AUTH_STATUS, json!({}))));
    let status = result_of(&status);
    assert_eq!(status["profile"]["username"], "ouvinte42");
    assert_eq!(status["profile"]["display_name"], "Ouvinte Silva");

    let out = daemon.handle(request(4, methods::AUTH_LOGOUT, json!({})));
    let Message::Event(event) = &out[1] else {
        panic!("event");
    };
    let changed: talune_protocol::payloads::AuthChanged =
        serde_json::from_value(event.params.clone()).unwrap();
    assert!(changed.auth.expect("auth").profile.is_none());
    let status = only(daemon.handle(request(5, methods::AUTH_STATUS, json!({}))));
    assert!(result_of(&status).get("profile").is_none());
}

#[test]
fn mute_set_toggles_and_emits_state() {
    let mut daemon = FakeDaemon::new();
    let messages = daemon.handle(request(1, methods::MUTE_SET, json!({"muted": true})));
    let Message::Response(response) = &messages[0] else {
        panic!("response");
    };
    assert_eq!(response.method.as_deref(), Some(methods::MUTE_SET));
    let snapshot: talune_protocol::payloads::StatusSnapshot =
        serde_json::from_value(response.result.clone().unwrap()).unwrap();
    assert_eq!(snapshot.muted, Some(true));

    let Message::Event(event) = &messages[1] else {
        panic!("event");
    };
    assert_eq!(event.method, events::PLAYBACK_STATE);
    let state: talune_protocol::payloads::PlaybackState =
        serde_json::from_value(event.params.clone()).unwrap();
    assert_eq!(state.muted, Some(true));

    let messages = daemon.handle(request(2, methods::MUTE_SET, json!({"muted": false})));
    let snapshot: talune_protocol::payloads::StatusSnapshot =
        serde_json::from_value(result_of(&messages[0])).unwrap();
    assert_eq!(snapshot.muted, Some(false));

    let invalid = daemon.handle(request(3, methods::MUTE_SET, json!({})));
    let Message::Response(response) = &invalid[0] else {
        panic!("response");
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::INVALID_REQUEST
    );
}

#[test]
fn play_with_index_starts_at_index_and_bounds_checked() {
    let mut daemon = FakeDaemon::new();
    let messages = daemon.handle(request(
        1,
        methods::PLAY,
        json!({"tracks": [10, 20, 30], "index": 1}),
    ));
    assert!(matches!(&messages[0], Message::Response(r) if r.error.is_none()));
    let status = only(daemon.handle(request(2, methods::STATUS, json!({}))));
    let snapshot: talune_protocol::payloads::StatusSnapshot =
        serde_json::from_value(result_of(&status)).unwrap();
    assert_eq!(snapshot.index, 1);
    assert_eq!(snapshot.track_id, Some(20));

    let out_of_bounds = daemon.handle(request(
        3,
        methods::PLAY,
        json!({"tracks": [10, 20, 30], "index": 5}),
    ));
    let Message::Response(response) = &out_of_bounds[0] else {
        panic!("response");
    };
    assert_eq!(
        response.error.as_ref().unwrap().code,
        error_codes::INVALID_REQUEST
    );
}

#[test]
fn hello_server_includes_qualities_and_repeat_modes() {
    let mut daemon = FakeDaemon::new();
    let messages = daemon.handle(Message::Hello(Hello::client(Peer {
        name: "test".into(),
        version: "0.1.0".into(),
        pid: None,
    })));
    let Message::Hello(reply) = &messages[0] else {
        panic!("hello");
    };
    let qualities = reply.qualities.as_ref().expect("qualities");
    assert_eq!(qualities.len(), 4);
    assert_eq!(qualities[0].id, "LOW");
    assert_eq!(qualities[2].id, "LOSSLESS");

    let modes = reply.repeat_modes.as_ref().expect("repeat_modes");
    assert_eq!(modes, &["Off", "All", "One"]);
}
