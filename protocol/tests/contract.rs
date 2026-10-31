use serde_json::json;
use talune_protocol::payloads::{
    AudioFormat, AuthChallenge, AuthChanged, AuthLoginParams, AuthState, DenialReason, DeviceLost,
    DeviceRecovered, OutputFallback, PlaybackDenial, PlaybackState, Quality, StatusSnapshot,
    TrackStarted,
};
use talune_protocol::{
    auth_flows, auth_states, capabilities, error_codes, events, hello_capabilities, methods,
    ok_response, output_modes, playback_states, Event, Hello, Message, Peer, ProtocolError,
    ProtocolVersion, Request, Response,
};

const FIXTURES: &[&str] = &[
    include_str!("../fixtures/hello-server.json"),
    include_str!("../fixtures/hello-client.json"),
    include_str!("../fixtures/request-search.json"),
    include_str!("../fixtures/response-ok.json"),
    include_str!("../fixtures/response-error.json"),
    include_str!("../fixtures/event-playback-state.json"),
    include_str!("../fixtures/event-track-started.json"),
    include_str!("../fixtures/event-output-fallback.json"),
    include_str!("../fixtures/event-device-lost.json"),
    include_str!("../fixtures/event-device-recovered.json"),
    include_str!("../fixtures/response-error-device.json"),
    include_str!("../fixtures/event-playback-denied.json"),
    include_str!("../fixtures/event-playback-denied-unknown.json"),
    include_str!("../fixtures/response-auth-status.json"),
    include_str!("../fixtures/event-playback-state-buffering.json"),
    include_str!("../fixtures/response-ok-with-method.json"),
    include_str!("../fixtures/response-status-seq.json"),
    include_str!("../fixtures/event-playback-state-seq.json"),
    include_str!("../fixtures/requests/ping.json"),
    include_str!("../fixtures/requests/status.json"),
    include_str!("../fixtures/requests/play.json"),
    include_str!("../fixtures/requests/pause.json"),
    include_str!("../fixtures/requests/resume.json"),
    include_str!("../fixtures/requests/stop.json"),
    include_str!("../fixtures/requests/seek.json"),
    include_str!("../fixtures/requests/next.json"),
    include_str!("../fixtures/requests/queue.get.json"),
    include_str!("../fixtures/requests/queue.set.json"),
    include_str!("../fixtures/requests/devices.list.json"),
    include_str!("../fixtures/requests/device.select.json"),
    include_str!("../fixtures/requests/exclusive.set.json"),
    include_str!("../fixtures/responses/ping.json"),
    include_str!("../fixtures/responses/status.json"),
    include_str!("../fixtures/responses/play.json"),
    include_str!("../fixtures/responses/pause.json"),
    include_str!("../fixtures/responses/resume.json"),
    include_str!("../fixtures/responses/stop.json"),
    include_str!("../fixtures/responses/seek.json"),
    include_str!("../fixtures/responses/next.json"),
    include_str!("../fixtures/responses/queue.get.json"),
    include_str!("../fixtures/responses/queue.set.json"),
    include_str!("../fixtures/responses/devices.list.json"),
    include_str!("../fixtures/responses/device.select.json"),
    include_str!("../fixtures/responses/exclusive.set.json"),
    include_str!("../fixtures/requests/volume.set.json"),
    include_str!("../fixtures/requests/previous.json"),
    include_str!("../fixtures/responses/volume.set.json"),
    include_str!("../fixtures/responses/previous.json"),
    include_str!("../fixtures/requests/search.json"),
    include_str!("../fixtures/requests/suggest.json"),
    include_str!("../fixtures/requests/track.json"),
    include_str!("../fixtures/requests/lyrics.json"),
    include_str!("../fixtures/requests/cache.stats.json"),
    include_str!("../fixtures/requests/cache.prune.json"),
    include_str!("../fixtures/requests/cache.clear.json"),
    include_str!("../fixtures/requests/library.stats.json"),
    include_str!("../fixtures/requests/library.sync.json"),
    include_str!("../fixtures/requests/auth.status.json"),
    include_str!("../fixtures/requests/settings.get.json"),
    include_str!("../fixtures/requests/settings.set.json"),
    include_str!("../fixtures/responses/search.json"),
    include_str!("../fixtures/responses/suggest.json"),
    include_str!("../fixtures/responses/track.json"),
    include_str!("../fixtures/responses/lyrics.json"),
    include_str!("../fixtures/responses/cache.stats.json"),
    include_str!("../fixtures/responses/cache.prune.json"),
    include_str!("../fixtures/responses/cache.clear.json"),
    include_str!("../fixtures/responses/library.stats.json"),
    include_str!("../fixtures/responses/library.sync.json"),
    include_str!("../fixtures/responses/auth.status.json"),
    include_str!("../fixtures/responses/settings.get.json"),
    include_str!("../fixtures/responses/settings.set.json"),
    include_str!("../fixtures/events/playback.state.json"),
    include_str!("../fixtures/events/track.started.json"),
    include_str!("../fixtures/events/track.ended.json"),
    include_str!("../fixtures/events/position.json"),
    include_str!("../fixtures/events/queue.changed.json"),
    include_str!("../fixtures/events/device.changed.json"),
    include_str!("../fixtures/events/device.lost.json"),
    include_str!("../fixtures/events/device.recovered.json"),
    include_str!("../fixtures/events/output.fallback.json"),
    include_str!("../fixtures/events/playback.denied.json"),
    include_str!("../fixtures/events/error.json"),
    include_str!("../fixtures/compat/v1_0/event-track-started.json"),
    include_str!("../fixtures/compat/v1_0/response-ok.json"),
    include_str!("../fixtures/compat/v1_1/hello-client-minor-1.json"),
    include_str!("../fixtures/compat/v1_1/event-track-started.json"),
    include_str!("../fixtures/compat/v1_2/status.json"),
    include_str!("../fixtures/compat/v1_3/status.json"),
    include_str!("../fixtures/compat/v1_3/event-playback-state.json"),
];

fn event(fixture: &str) -> Event {
    let Message::Event(event) = Message::parse(fixture).unwrap() else {
        panic!("fixture não é evento");
    };
    event
}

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
        method: None,
        result: None,
        error: None,
    };
    assert!(!neither.is_valid());

    let both = Response {
        id: 1,
        method: None,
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
        json!([
            "playback",
            "library",
            "catalog",
            "lyrics",
            "events",
            "auth",
            "auth.device"
        ])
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

#[test]
fn playback_state_fixture_is_typed() {
    let state: PlaybackState = event(FIXTURES[5]).payload().unwrap();
    assert_eq!(state.status, playback_states::PLAYING);
}

fn snapshot(buffering: Option<bool>) -> StatusSnapshot {
    StatusSnapshot {
        status: playback_states::PLAYING.into(),
        track_id: Some(42),
        index: 0,
        position_ms: 1_500,
        duration_ms: 180_000,
        format: AudioFormat {
            sample_rate: 44_100,
            channels: 2,
            bits: 16,
            valid_bits: 16,
        },
        device: None,
        bit_perfect: false,
        autoplay: true,
        repeat: "off".into(),
        volume: 0.8,
        error: None,
        finished: Vec::new(),
        device_id: None,
        mode: None,
        fallback_reason: None,
        buffering,
        seq: None,
    }
}

#[test]
fn playback_state_without_buffering_keeps_none() {
    let state: PlaybackState = event(FIXTURES[5]).payload().unwrap();
    assert_eq!(state.buffering, None);
}

#[test]
fn playback_state_with_buffering_parses() {
    let state: PlaybackState = event(include_str!(
        "../fixtures/event-playback-state-buffering.json"
    ))
    .payload()
    .unwrap();
    assert_eq!(state.status, playback_states::PLAYING);
    assert_eq!(state.buffering, Some(true));
}

#[test]
fn playback_state_serializes_buffering_only_when_set() {
    let absent = serde_json::to_value(PlaybackState {
        status: playback_states::PLAYING.into(),
        buffering: None,
    })
    .unwrap();
    assert_eq!(absent, json!({"status": "Playing"}));

    let paused = serde_json::to_value(PlaybackState {
        status: playback_states::PAUSED.into(),
        buffering: Some(false),
    })
    .unwrap();
    assert_eq!(paused, json!({"status": "Paused", "buffering": false}));

    let buffering = serde_json::to_value(PlaybackState {
        status: playback_states::PLAYING.into(),
        buffering: Some(true),
    })
    .unwrap();
    assert_eq!(buffering, json!({"status": "Playing", "buffering": true}));
}

#[test]
fn status_snapshot_serializes_buffering_only_when_set() {
    let absent = serde_json::to_value(snapshot(None)).unwrap();
    assert!(absent.get("buffering").is_none());

    let active = serde_json::to_value(snapshot(Some(true))).unwrap();
    assert_eq!(active.get("buffering"), Some(&json!(true)));

    let resumed = serde_json::to_value(snapshot(Some(false))).unwrap();
    assert_eq!(resumed.get("buffering"), Some(&json!(false)));
}

#[test]
fn status_snapshot_from_v1_2_engine_still_parses() {
    let line = r#"{"status":"Playing","track_id":42,"index":0,"position_ms":1500,"duration_ms":180000,"sample_rate":44100,"channels":2,"bits":16,"valid_bits":16,"device":null,"bit_perfect":false,"autoplay":true,"repeat":"off","volume":0.8,"error":null}"#;
    let snapshot: StatusSnapshot = serde_json::from_str(line).unwrap();
    assert_eq!(snapshot.buffering, None);
}

#[test]
fn track_started_keeps_flat_format_on_the_wire() {
    let started: TrackStarted = event(FIXTURES[6]).payload().unwrap();
    assert_eq!(
        started.format,
        AudioFormat {
            sample_rate: 96_000,
            channels: 2,
            bits: 32,
            valid_bits: 24,
        }
    );
    assert_eq!(started.mode.as_deref(), Some(output_modes::EXCLUSIVE));
    let encoded = Event::with_payload(events::TRACK_STARTED, &started).unwrap();
    assert_eq!(encoded.params["sample_rate"], 96_000);
    assert!(encoded.params.get("format").is_none());
}

#[test]
fn track_started_from_v1_0_engine_still_parses() {
    let line = r#"{"type":"event","method":"track.started","params":{"track_id":1,"index":0,"sample_rate":44100,"channels":2,"bits":16,"valid_bits":16,"bit_perfect":false,"device":null}}"#;
    let started: TrackStarted = event(line).payload().unwrap();
    assert_eq!(started.mode, None);
    assert_eq!(started.device_id, None);
}

#[test]
fn device_events_are_typed() {
    let fallback: OutputFallback = event(FIXTURES[7]).payload().unwrap();
    assert_eq!(fallback.code, error_codes::DEVICE_BUSY);
    assert_eq!(fallback.mode, output_modes::SHARED);

    let lost: DeviceLost = event(FIXTURES[8]).payload().unwrap();
    assert_eq!(lost.device_id.as_deref(), Some("usb-dac-uid"));

    let recovered: DeviceRecovered = event(FIXTURES[9]).payload().unwrap();
    assert_eq!(recovered.mode, output_modes::SHARED);
}

#[test]
fn device_error_response_is_retryable() {
    let Message::Response(response) = Message::parse(FIXTURES[10]).unwrap() else {
        panic!("fixture não é resposta");
    };
    let error = response.error.unwrap();
    assert_eq!(error.code, error_codes::DEVICE_DISCONNECTED);
    assert!(error.retryable);
}

#[test]
fn payload_mismatch_is_invalid_message() {
    let error = event(FIXTURES[8]).payload::<TrackStarted>().unwrap_err();
    assert_eq!(error.code, error_codes::INVALID_MESSAGE);
}

#[test]
fn unknown_quality_code_survives_roundtrip() {
    assert_eq!(Quality::parse("MEGA_LOSSLESS"), None);
    let tier: Quality = serde_json::from_str("\"MEGA_LOSSLESS\"").unwrap();
    assert_eq!(tier.as_str(), "MEGA_LOSSLESS");
    assert_eq!(serde_json::to_string(&tier).unwrap(), "\"MEGA_LOSSLESS\"");
}

#[test]
fn unknown_denial_reason_survives_roundtrip() {
    let denial: PlaybackDenial = event(include_str!(
        "../fixtures/event-playback-denied-unknown.json"
    ))
    .payload()
    .unwrap();
    assert_eq!(DenialReason::parse("spatial_audio"), None);
    assert_eq!(denial.reason.as_str(), "spatial_audio");
    let encoded = Event::with_payload(events::PLAYBACK_DENIED, &denial).unwrap();
    assert_eq!(encoded.params["reason"], "spatial_audio");
}

#[test]
fn response_with_method_serializes_and_parses() {
    let response = Response::ok_for(methods::STATUS, 7, json!({"status": "Playing"}));
    let line = Message::Response(response.clone()).to_line().unwrap();
    assert!(line.contains(r#""method":"status""#));
    assert_eq!(Message::parse(&line).unwrap(), Message::Response(response));
}

#[test]
fn response_with_method_fixture_parses() {
    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/response-ok-with-method.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    assert_eq!(response.method.as_deref(), Some("ping"));
    assert_eq!(response.result, Some(json!({"pong": true})));
}

#[test]
fn response_without_method_still_parses() {
    let message = Message::parse(r#"{"type":"response","id":7,"result":{}}"#).unwrap();
    let Message::Response(response) = message else {
        panic!("response")
    };
    assert_eq!(response.method, None);
}

#[test]
fn error_response_for_keeps_method() {
    let response = Response::error_for(
        "settings.get",
        3,
        ProtocolError::new(error_codes::UNSUPPORTED_METHOD, "não suportado"),
    );
    assert_eq!(response.method.as_deref(), Some("settings.get"));
    assert!(response.is_valid());
}

#[test]
fn event_seq_is_optional_and_serialized_when_set() {
    let event = Event::with_seq(9, events::POSITION, json!({"position_ms": 1}));
    let line = Message::Event(event).to_line().unwrap();
    assert!(line.contains(r#""seq":9"#));

    let old: Event =
        serde_json::from_str(r#"{"type":"event","method":"position","params":{"position_ms":1}}"#)
            .unwrap();
    assert_eq!(old.seq, None);
}

#[test]
fn status_snapshot_seq_is_optional() {
    let mut current = snapshot(None);
    current.seq = Some(9);
    let encoded = serde_json::to_value(&current).unwrap();
    assert_eq!(encoded["seq"], 9);

    let old = serde_json::to_value(snapshot(None)).unwrap();
    assert!(old.get("seq").is_none());
}

#[test]
fn settings_responses_are_typed_unsupported_method() {
    for fixture in [
        include_str!("../fixtures/responses/settings.get.json"),
        include_str!("../fixtures/responses/settings.set.json"),
    ] {
        let Message::Response(response) = Message::parse(fixture).unwrap() else {
            panic!("fixture não é resposta");
        };
        assert!(response.is_valid());
        assert_eq!(
            response.error.unwrap().code,
            error_codes::UNSUPPORTED_METHOD
        );
    }
}

#[test]
fn auth_status_result_is_typed() {
    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/auth.status.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    assert_eq!(response.method.as_deref(), Some(methods::AUTH_STATUS));
    let auth: AuthState = serde_json::from_value(response.result.unwrap()).unwrap();
    assert!(auth.logged_in);
    assert_eq!(auth.tier, Some(Quality::Lossless));
    assert_eq!(auth.country.as_deref(), Some("BR"));
}

#[test]
fn parses_v1_0_and_v1_2_fixtures() {
    for fixture in [
        include_str!("../fixtures/compat/v1_0/event-track-started.json"),
        include_str!("../fixtures/compat/v1_0/response-ok.json"),
        include_str!("../fixtures/compat/v1_1/hello-client-minor-1.json"),
        include_str!("../fixtures/compat/v1_1/event-track-started.json"),
        include_str!("../fixtures/compat/v1_2/status.json"),
        include_str!("../fixtures/compat/v1_3/status.json"),
        include_str!("../fixtures/compat/v1_3/event-playback-state.json"),
    ] {
        let message = Message::parse(fixture).unwrap();
        let encoded = message.to_line().unwrap();
        assert!(Message::parse(&encoded).is_ok());
    }
}

#[test]
fn event_fixture_keeps_seq_when_present() {
    let position = event(include_str!("../fixtures/events/position.json"));
    assert_eq!(position.method, events::POSITION);
    assert_eq!(position.seq, Some(4));
}

#[test]
fn ui_methods_are_additive_and_unsupported_by_the_engine() {
    assert_eq!(methods::VOLUME_SET, "volume.set");
    assert_eq!(methods::PREVIOUS, "previous");
    for fixture in [
        include_str!("../fixtures/responses/volume.set.json"),
        include_str!("../fixtures/responses/previous.json"),
    ] {
        let Message::Response(response) = Message::parse(fixture).unwrap() else {
            panic!("fixture não é resposta");
        };
        assert_eq!(
            response.error.unwrap().code,
            error_codes::UNSUPPORTED_METHOD
        );
    }
}

#[test]
fn protocol_version_is_1_5() {
    assert_eq!(ProtocolVersion::CURRENT.major, 1);
    assert_eq!(ProtocolVersion::CURRENT.minor, 5);
}

#[test]
fn method_and_event_lists_are_stable() {
    assert_eq!(methods::ALL.len(), 29);
    assert_eq!(events::ALL.len(), 12);
}

#[test]
fn hello_announces_auth_capabilities() {
    let capabilities = hello_capabilities();
    let names: Vec<&str> = capabilities
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap())
        .collect();
    assert!(names.contains(&capabilities::AUTH));
    assert!(names.contains(&capabilities::AUTH_DEVICE));
}

#[test]
fn auth_login_result_is_a_challenge_without_secrets() {
    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/auth.login.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    assert_eq!(response.method.as_deref(), Some(methods::AUTH_LOGIN));
    let value = response.result.unwrap();
    assert!(value.get("device_code").is_none());
    let challenge: AuthChallenge = serde_json::from_value(value).unwrap();
    assert_eq!(challenge.flow, auth_flows::DEVICE);
    assert!(!challenge.login_id.is_empty());
    assert!(!challenge.user_code.is_empty());
    assert!(challenge.verification_uri_complete.is_some());
    assert!(challenge.expires_in > 0);
}

#[test]
fn auth_login_request_defaults_to_device_flow() {
    let Message::Request(request) =
        Message::parse(include_str!("../fixtures/requests/auth.login.json")).unwrap()
    else {
        panic!("fixture não é request");
    };
    assert_eq!(request.method, methods::AUTH_LOGIN);
    let params: AuthLoginParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.flow(), auth_flows::DEVICE);
    let empty: AuthLoginParams = serde_json::from_value(json!({})).unwrap();
    assert_eq!(empty.flow(), auth_flows::DEVICE);
}

#[test]
fn auth_changed_fixtures_cover_every_state() {
    let mut states = Vec::new();
    for fixture in [
        include_str!("../fixtures/events/auth.changed.json"),
        include_str!("../fixtures/events/auth.changed.logged_in.json"),
        include_str!("../fixtures/events/auth.changed.failed.json"),
        include_str!("../fixtures/events/auth.changed.logged_out.json"),
    ] {
        let parsed = event(fixture);
        assert_eq!(parsed.method, events::AUTH_CHANGED);
        assert!(parsed.seq.is_some());
        let changed: AuthChanged = parsed.payload().unwrap();
        states.push(changed.state);
    }
    assert_eq!(
        states,
        [
            auth_states::PENDING,
            auth_states::LOGGED_IN,
            auth_states::FAILED,
            auth_states::LOGGED_OUT,
        ]
    );
}

#[test]
fn auth_changed_ignores_unknown_state_and_reason() {
    let changed: AuthChanged = serde_json::from_value(json!({
        "state": "reauthenticating",
        "reason": "mfa_required",
        "extra": 1
    }))
    .unwrap();
    assert_eq!(changed.state, "reauthenticating");
    assert_eq!(changed.reason.as_deref(), Some("mfa_required"));
}

#[test]
fn auth_state_pending_is_optional() {
    let legacy: AuthState = serde_json::from_value(json!({"logged_in": false})).unwrap();
    assert_eq!(legacy.pending, None);
    let encoded = serde_json::to_value(&legacy).unwrap();
    assert!(encoded.get("pending").is_none());
}

#[test]
fn v1_4_auth_status_is_accepted() {
    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/compat/v1_4/auth.status.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    let auth: AuthState = serde_json::from_value(response.result.unwrap()).unwrap();
    assert!(auth.logged_in);
    assert_eq!(auth.pending, None);
}

#[test]
fn auth_logout_is_idempotent_empty_result() {
    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/auth.logout.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    assert_eq!(response.method.as_deref(), Some(methods::AUTH_LOGOUT));
    assert!(response.is_valid());
    assert!(response.error.is_none());
}
