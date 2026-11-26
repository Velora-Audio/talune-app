use serde_json::json;
use talune_protocol::payloads::{
    AudioFormat, AuthChallenge, AuthChanged, AuthCompleteParams, AuthLoginParams, AuthState,
    CatalogDetailParams, CatalogHomeParams, CatalogItem, CatalogMoreParams, CatalogPage,
    CatalogSection, DenialReason, DeviceLost, DeviceRecovered, FallbackInfo, LibraryQueryParams,
    LibraryQueryResult, NegotiatedFormat, OutputFallback, PlaybackDenial, PlaybackState, Quality,
    QueueShuffleParams, QueueShuffleResult, QueueShuffleScope, QueueSnapshot, QueueSource,
    QueueUnshuffleResult, RepeatSetParams, SearchFilters, SearchParams, StatusSnapshot,
    TrackDetail, TrackStarted, UserProfile,
};
use talune_protocol::{
    audiences, auth_flows, auth_states, capabilities, catalog_feeds, catalog_limits, error_codes,
    events, hello_capabilities, item_types, library_kinds, library_limits, library_sorts, methods,
    ok_response, output_modes, playback_states, queue_scope_kinds, queue_source_kinds,
    search_limits, search_scopes, search_sorts, search_types, section_kinds, section_layouts,
    Event, Hello, Message, Peer, ProtocolError, ProtocolVersion, Request, Response,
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
    include_str!("../fixtures/requests/queue.shuffle.json"),
    include_str!("../fixtures/requests/queue.unshuffle.json"),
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
    include_str!("../fixtures/responses/queue.shuffle.json"),
    include_str!("../fixtures/responses/queue.unshuffle.json"),
    include_str!("../fixtures/responses/devices.list.json"),
    include_str!("../fixtures/responses/device.select.json"),
    include_str!("../fixtures/responses/exclusive.set.json"),
    include_str!("../fixtures/requests/volume.set.json"),
    include_str!("../fixtures/requests/mute.set.json"),
    include_str!("../fixtures/requests/quality.set.json"),
    include_str!("../fixtures/requests/quality.set.alias.json"),
    include_str!("../fixtures/requests/previous.json"),
    include_str!("../fixtures/responses/volume.set.json"),
    include_str!("../fixtures/responses/mute.set.json"),
    include_str!("../fixtures/responses/quality.set.json"),
    include_str!("../fixtures/responses/previous.json"),
    include_str!("../fixtures/requests/search.json"),
    include_str!("../fixtures/requests/search.catalog.json"),
    include_str!("../fixtures/requests/search.library.json"),
    include_str!("../fixtures/requests/suggest.json"),
    include_str!("../fixtures/requests/track.json"),
    include_str!("../fixtures/requests/lyrics.json"),
    include_str!("../fixtures/requests/cache.stats.json"),
    include_str!("../fixtures/requests/cache.prune.json"),
    include_str!("../fixtures/requests/cache.clear.json"),
    include_str!("../fixtures/requests/library.stats.json"),
    include_str!("../fixtures/requests/library.sync.json"),
    include_str!("../fixtures/requests/library.query.json"),
    include_str!("../fixtures/requests/auth.status.json"),
    include_str!("../fixtures/requests/auth.login.json"),
    include_str!("../fixtures/requests/auth.login.external.json"),
    include_str!("../fixtures/requests/auth.complete.json"),
    include_str!("../fixtures/requests/settings.get.json"),
    include_str!("../fixtures/requests/settings.set.json"),
    include_str!("../fixtures/responses/search.json"),
    include_str!("../fixtures/responses/search.catalog.json"),
    include_str!("../fixtures/responses/search.library.json"),
    include_str!("../fixtures/responses/suggest.json"),
    include_str!("../fixtures/responses/track.json"),
    include_str!("../fixtures/responses/lyrics.json"),
    include_str!("../fixtures/responses/cache.stats.json"),
    include_str!("../fixtures/responses/cache.prune.json"),
    include_str!("../fixtures/responses/cache.clear.json"),
    include_str!("../fixtures/responses/library.stats.json"),
    include_str!("../fixtures/responses/library.sync.json"),
    include_str!("../fixtures/responses/library.query.json"),
    include_str!("../fixtures/responses/auth.status.json"),
    include_str!("../fixtures/responses/auth.login.json"),
    include_str!("../fixtures/responses/auth.login.external.json"),
    include_str!("../fixtures/responses/auth.complete.json"),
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
    include_str!("../fixtures/compat/v1_4/auth.status.json"),
    include_str!("../fixtures/compat/v1_5/hello-server.json"),
    include_str!("../fixtures/compat/v1_6/hello-server.json"),
    include_str!("../fixtures/responses/catalog.home.editorial.json"),
    include_str!("../fixtures/requests/image.get.json"),
    include_str!("../fixtures/requests/image.get.ticket.json"),
    include_str!("../fixtures/responses/image.get.json"),
    include_str!("../fixtures/responses/image.get.ticket_expired.json"),
    include_str!("../fixtures/requests/video.get.json"),
    include_str!("../fixtures/responses/video.get.json"),
    include_str!("../fixtures/responses/video.get.not_found.json"),
    include_str!("../fixtures/requests/settings.get.cover_quality.json"),
    include_str!("../fixtures/responses/settings.get.cover_quality.json"),
    include_str!("../fixtures/requests/settings.set.cover_animated.json"),
    include_str!("../fixtures/responses/settings.set.cover_animated.json"),
    include_str!("../fixtures/responses/settings.set.cover_quality.invalid.json"),
    include_str!("../fixtures/responses/catalog.album.video_cover.json"),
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
            "auth.device",
            "auth.external",
            "catalog.browse",
            "catalog.guest",
            "catalog.feeds",
            "images",
            "videos",
            "settings",
            "cache_covers",
            "library.write",
            "collection.extras",
            "collection.mixes",
            "collection.feed",
            "scrobble"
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
        repeat: "Off".into(),
        volume: 0.8,
        error: None,
        finished: Vec::new(),
        device_id: None,
        mode: None,
        fallback_reason: None,
        buffering,
        seq: None,
        source: None,
        quality_tier: None,
        quality_label: None,
        quality_requested: None,
        muted: None,
        volume_locked: None,
        volume_lock_reason: None,
        volume_forced: None,
        output: None,
        converted: None,
        fallback: None,
        saved: None,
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
        position_ms: None,
        duration_ms: None,
        repeat: None,
        source: None,
        volume: None,
        muted: None,
    })
    .unwrap();
    assert_eq!(absent, json!({"status": "Playing"}));

    let paused = serde_json::to_value(PlaybackState {
        status: playback_states::PAUSED.into(),
        buffering: Some(false),
        position_ms: None,
        duration_ms: None,
        repeat: None,
        source: None,
        volume: None,
        muted: None,
    })
    .unwrap();
    assert_eq!(paused, json!({"status": "Paused", "buffering": false}));

    let buffering = serde_json::to_value(PlaybackState {
        status: playback_states::PLAYING.into(),
        buffering: Some(true),
        position_ms: Some(1_500),
        duration_ms: Some(180_000),
        repeat: None,
        source: None,
        volume: None,
        muted: None,
    })
    .unwrap();
    assert_eq!(
        buffering,
        json!({
            "status": "Playing",
            "buffering": true,
            "position_ms": 1500,
            "duration_ms": 180000
        })
    );
}

#[test]
fn status_snapshot_serializes_buffering_only_when_set() {
    let absent = serde_json::to_value(snapshot(None)).unwrap();
    assert!(absent.get("buffering").is_none());
    assert!(absent.get("source").is_none());
    assert!(absent.get("quality_tier").is_none());
    assert!(absent.get("quality_label").is_none());
    assert!(absent.get("volume_forced").is_none());

    let active = serde_json::to_value(snapshot(Some(true))).unwrap();
    assert_eq!(active.get("buffering"), Some(&json!(true)));

    let resumed = serde_json::to_value(snapshot(Some(false))).unwrap();
    assert_eq!(resumed.get("buffering"), Some(&json!(false)));
}

#[test]
fn queue_source_serializes_optional_item_only_when_set() {
    let full = QueueSource {
        kind: queue_source_kinds::ALBUM.into(),
        title: "Desire".into(),
        item_type: Some(item_types::ALBUM.into()),
        item_id: Some("7".into()),
    };
    let value = serde_json::to_value(&full).unwrap();
    assert_eq!(
        value,
        json!({
            "kind": "album",
            "title": "Desire",
            "item_type": "album",
            "item_id": "7"
        })
    );

    let minimal = QueueSource {
        kind: queue_source_kinds::SEARCH.into(),
        title: "Busca".into(),
        item_type: None,
        item_id: None,
    };
    let value = serde_json::to_value(&minimal).unwrap();
    assert_eq!(value, json!({"kind": "search", "title": "Busca"}));
}

#[test]
fn playback_state_parses_source() {
    let state: PlaybackState = event(include_str!(
        "../fixtures/events/playback.state.source.json"
    ))
    .payload()
    .unwrap();
    let source = state.source.expect("source");
    assert_eq!(source.kind, queue_source_kinds::ARTIST);
    assert_eq!(source.title, "Bob Dylan");
    assert_eq!(source.item_type.as_deref(), Some(item_types::ARTIST));
    assert_eq!(source.item_id.as_deref(), Some("3"));
}

#[test]
fn track_started_parses_quality_tier_and_label() {
    let started: TrackStarted = event(include_str!(
        "../fixtures/events/track.started.quality.json"
    ))
    .payload()
    .unwrap();
    assert_eq!(started.quality_tier.as_deref(), Some("hi_res"));
    assert_eq!(started.quality_label.as_deref(), Some("24-BIT 96KHZ"));
}

#[test]
fn status_snapshot_parses_source_quality_and_volume_forced() {
    let text = include_str!("../fixtures/responses/status.quality.json");
    let envelope: serde_json::Value = serde_json::from_str(text).unwrap();
    let snapshot: StatusSnapshot =
        serde_json::from_value(envelope.get("result").cloned().unwrap()).unwrap();
    let source = snapshot.source.expect("source");
    assert_eq!(source.kind, queue_source_kinds::ALBUM);
    assert_eq!(source.title, "Desire");
    assert_eq!(snapshot.quality_tier.as_deref(), Some("lossless"));
    assert_eq!(snapshot.quality_label.as_deref(), Some("16-BIT 44.1KHZ"));
    assert_eq!(snapshot.volume_forced, Some(false));
}

#[test]
fn queue_snapshot_parses_source() {
    let text = include_str!("../fixtures/responses/queue.get.source.json");
    let envelope: serde_json::Value = serde_json::from_str(text).unwrap();
    let snapshot: QueueSnapshot =
        serde_json::from_value(envelope.get("result").cloned().unwrap()).unwrap();
    let source = snapshot.source.expect("source");
    assert_eq!(source.kind, queue_source_kinds::PLAYLIST);
    assert_eq!(source.title, "Favoritas");
    assert_eq!(snapshot.shuffled, Some(true));
}

#[test]
fn status_snapshot_serializes_source_quality_and_volume_forced_only_when_set() {
    let mut with_all = snapshot(None);
    with_all.source = Some(QueueSource {
        kind: queue_source_kinds::LIBRARY.into(),
        title: "Músicas".into(),
        item_type: None,
        item_id: None,
    });
    with_all.quality_tier = Some("lossless".into());
    with_all.quality_label = Some("16-BIT 44.1KHZ".into());
    with_all.volume_forced = Some(false);
    let value = serde_json::to_value(&with_all).unwrap();
    assert_eq!(
        value.get("source").and_then(|s| s.get("kind")),
        Some(&json!("library"))
    );
    assert_eq!(value.get("quality_tier"), Some(&json!("lossless")));
    assert_eq!(value.get("quality_label"), Some(&json!("16-BIT 44.1KHZ")));
    assert_eq!(value.get("volume_forced"), Some(&json!(false)));
}

#[test]
fn status_snapshot_from_v1_2_engine_still_parses() {
    let line = r#"{"status":"Playing","track_id":42,"index":0,"position_ms":1500,"duration_ms":180000,"sample_rate":44100,"channels":2,"bits":16,"valid_bits":16,"device":null,"bit_perfect":false,"autoplay":true,"repeat":"off","volume":0.8,"error":null}"#;
    let snapshot: StatusSnapshot = serde_json::from_str(line).unwrap();
    assert_eq!(snapshot.buffering, None);
    assert_eq!(snapshot.saved, None);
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
    assert_eq!(started.saved, Some(true));
    let encoded = Event::with_payload(events::TRACK_STARTED, &started).unwrap();
    assert_eq!(encoded.params["sample_rate"], 96_000);
    assert!(encoded.params.get("format").is_none());
}

#[test]
fn saved_is_absent_on_the_wire_when_unknown() {
    let bare = snapshot(None);
    let value = serde_json::to_value(&bare).unwrap();
    assert!(value.get("saved").is_none());
    let mut marked = snapshot(None);
    marked.saved = Some(true);
    let value = serde_json::to_value(&marked).unwrap();
    assert_eq!(value.get("saved"), Some(&json!(true)));
    let back: StatusSnapshot = serde_json::from_value(value).unwrap();
    assert_eq!(back.saved, Some(true));
}

#[test]
fn track_started_from_v1_0_engine_still_parses() {
    let line = r#"{"type":"event","method":"track.started","params":{"track_id":1,"index":0,"sample_rate":44100,"channels":2,"bits":16,"valid_bits":16,"bit_perfect":false,"device":null}}"#;
    let started: TrackStarted = event(line).payload().unwrap();
    assert_eq!(started.mode, None);
    assert_eq!(started.device_id, None);
    assert_eq!(started.saved, None);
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
        include_str!("../fixtures/compat/v1_12/status.json"),
        include_str!("../fixtures/compat/v1_12/track.json"),
        include_str!("../fixtures/compat/v1_12/track.started.json"),
    ] {
        let message = Message::parse(fixture).unwrap();
        let encoded = message.to_line().unwrap();
        assert!(Message::parse(&encoded).is_ok());
    }
}

#[test]
fn v1_12_engine_response_stays_valid_on_a_1_13_client() {
    let Message::Response(status) =
        Message::parse(include_str!("../fixtures/compat/v1_12/status.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    let snapshot: StatusSnapshot = serde_json::from_value(status.result.unwrap()).unwrap();
    assert_eq!(snapshot.repeat, "off");
    assert_eq!(snapshot.output, None);
    assert_eq!(snapshot.converted, None);
    assert_eq!(snapshot.fallback, None);

    let Message::Response(track) =
        Message::parse(include_str!("../fixtures/compat/v1_12/track.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    let detail: TrackDetail = serde_json::from_value(track.result.unwrap()).unwrap();
    assert_eq!(detail.id, 1);
    assert_eq!(detail.artist, None);

    let started: TrackStarted = event(include_str!("../fixtures/compat/v1_12/track.started.json"))
        .payload()
        .unwrap();
    assert_eq!(started.title, None);
    assert_eq!(started.output, None);
}

#[test]
fn event_fixture_keeps_seq_when_present() {
    let position = event(include_str!("../fixtures/events/position.json"));
    assert_eq!(position.method, events::POSITION);
    assert_eq!(position.seq, Some(4));
}

#[test]
fn volume_set_response_is_a_success() {
    assert_eq!(methods::VOLUME_SET, "volume.set");
    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/volume.set.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    assert_eq!(response.method.as_deref(), Some(methods::VOLUME_SET));
    assert!(response.error.is_none());
    assert_eq!(response.result.unwrap(), json!({}));
}

#[test]
fn protocol_version_is_1_25() {
    assert_eq!(ProtocolVersion::CURRENT.major, 1);
    assert_eq!(ProtocolVersion::CURRENT.minor, 25);
}

#[test]
fn method_and_event_lists_are_stable() {
    assert_eq!(methods::ALL.len(), 62);
    assert_eq!(events::ALL.len(), 14);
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
    assert!(names.contains(&capabilities::AUTH_EXTERNAL));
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
fn auth_external_challenge_carries_the_pkce_url_without_secrets() {
    let Message::Response(response) = Message::parse(include_str!(
        "../fixtures/responses/auth.login.external.json"
    ))
    .unwrap() else {
        panic!("fixture não é resposta");
    };
    assert_eq!(response.method.as_deref(), Some(methods::AUTH_LOGIN));
    let challenge: AuthChallenge = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(challenge.flow, auth_flows::EXTERNAL);
    assert!(challenge.user_code.is_empty());
    assert_eq!(challenge.interval, 0);
    assert_eq!(challenge.expires_in, 300);
    assert!(challenge.verification_uri.starts_with("https://"));
    assert!(challenge
        .verification_uri
        .contains("code_challenge_method=S256"));
    assert!(challenge.verification_uri.contains("state="));
    assert!(challenge.verification_uri_complete.is_none());

    let encoded = serde_json::to_string(&challenge).unwrap();
    for forbidden in [
        "code_verifier",
        "device_code",
        "access_token",
        "refresh_token",
    ] {
        assert!(!encoded.contains(forbidden), "desafio contém {forbidden}");
    }
}

#[test]
fn auth_login_accepts_the_external_flow() {
    let Message::Request(request) = Message::parse(include_str!(
        "../fixtures/requests/auth.login.external.json"
    ))
    .unwrap() else {
        panic!("fixture não é request");
    };
    assert_eq!(request.method, methods::AUTH_LOGIN);
    let params: AuthLoginParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.flow(), auth_flows::EXTERNAL);
}

#[test]
fn auth_complete_request_and_response_are_typed() {
    let Message::Request(request) =
        Message::parse(include_str!("../fixtures/requests/auth.complete.json")).unwrap()
    else {
        panic!("fixture não é request");
    };
    assert_eq!(request.method, methods::AUTH_COMPLETE);
    let params: AuthCompleteParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.login_id, "login-0002");
    assert!(params.callback_url.contains("code="));

    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/auth.complete.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    assert_eq!(response.method.as_deref(), Some(methods::AUTH_COMPLETE));
    let auth: AuthState = serde_json::from_value(response.result.unwrap()).unwrap();
    assert!(auth.logged_in);
    assert_eq!(auth.tier, Some(Quality::Lossless));
}

#[test]
fn auth_complete_params_require_both_fields() {
    assert!(serde_json::from_value::<AuthCompleteParams>(json!({"login_id": "a"})).is_err());
    assert!(serde_json::from_value::<AuthCompleteParams>(json!({"callback_url": "b"})).is_err());
    assert!(serde_json::from_value::<AuthCompleteParams>(
        json!({"login_id": "", "callback_url": ""})
    )
    .is_ok());
}

#[test]
fn v1_6_hello_is_accepted_without_auth_external() {
    let Message::Hello(server) =
        Message::parse(include_str!("../fixtures/compat/v1_6/hello-server.json")).unwrap()
    else {
        panic!("fixture não é hello");
    };
    let client = Hello::client(Peer {
        name: "talune-client".into(),
        version: "0.5.0".into(),
        pid: None,
    });
    assert_eq!(server.protocol.minor, 6);
    assert!(client.accepts(&server));
    assert!(!server
        .capabilities
        .iter()
        .any(|value| value == capabilities::AUTH_EXTERNAL));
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

fn catalog_result(fixture: &str) -> serde_json::Value {
    let Message::Response(response) = Message::parse(fixture).unwrap() else {
        panic!("fixture não é resposta");
    };
    assert!(response.is_valid());
    response.result.expect("resposta sem result")
}

fn catalog_page(fixture: &str) -> CatalogPage {
    serde_json::from_value(catalog_result(fixture)).unwrap()
}

fn catalog_error(fixture: &str) -> ProtocolError {
    let Message::Response(response) = Message::parse(fixture).unwrap() else {
        panic!("fixture não é resposta");
    };
    assert!(response.is_valid());
    response.error.expect("resposta sem error")
}

fn catalog_request_params(fixture: &str, method: &str) -> serde_json::Value {
    let Message::Request(request) = Message::parse(fixture).unwrap() else {
        panic!("fixture não é request");
    };
    assert_eq!(request.method, method);
    request.params
}

#[test]
fn hello_announces_catalog_capabilities() {
    let capabilities = hello_capabilities();
    let names: Vec<&str> = capabilities
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap())
        .collect();
    assert!(names.contains(&capabilities::CATALOG));
    assert!(names.contains(&capabilities::CATALOG_BROWSE));
    assert!(names.contains(&capabilities::CATALOG_GUEST));
}

#[test]
fn v1_5_server_hello_is_accepted_without_catalog_browse() {
    let Message::Hello(server) =
        Message::parse(include_str!("../fixtures/compat/v1_5/hello-server.json")).unwrap()
    else {
        panic!("fixture não é hello");
    };
    let client = Hello::client(Peer {
        name: "talune-client".into(),
        version: "0.4.0".into(),
        pid: None,
    });
    assert_eq!(server.protocol.minor, 5);
    assert!(client.accepts(&server));
    assert!(server
        .capabilities
        .iter()
        .any(|value| value == capabilities::CATALOG));
    assert!(!server
        .capabilities
        .iter()
        .any(|value| value == capabilities::CATALOG_BROWSE));
    assert!(!server
        .capabilities
        .iter()
        .any(|value| value == capabilities::CATALOG_GUEST));
}

#[test]
fn guest_home_serves_popular_artists_and_flags_personal_section() {
    let page = catalog_page(include_str!("../fixtures/responses/catalog.home.json"));
    assert!(page.is_guest());
    assert_eq!(page.audience.as_deref(), Some(audiences::GUEST));
    assert!(page.item.is_none());
    let popular = page.section(section_kinds::POPULAR_ARTISTS).unwrap();
    assert!(!popular.items.is_empty());
    assert!(popular
        .items
        .iter()
        .all(|item| item.item_type == item_types::ARTIST));
    assert!(popular.has_more());
    let locked = page.section("made_for_you").unwrap();
    assert!(locked.needs_session());
    assert!(locked.items.is_empty());
}

#[test]
fn user_home_fills_the_personal_section() {
    let page = catalog_page(include_str!("../fixtures/responses/catalog.home.user.json"));
    assert!(!page.is_guest());
    let personal = page.section("made_for_you").unwrap();
    assert!(!personal.needs_session());
    assert_eq!(personal.items.len(), 1);
    assert_eq!(personal.items[0].item_type, item_types::PLAYLIST);
}

#[test]
fn home_sections_keep_unique_ids_and_bounded_cursors() {
    for fixture in [
        include_str!("../fixtures/responses/catalog.home.json"),
        include_str!("../fixtures/responses/catalog.home.user.json"),
        include_str!("../fixtures/responses/catalog.artist.json"),
        include_str!("../fixtures/responses/catalog.album.json"),
        include_str!("../fixtures/responses/catalog.playlist.json"),
    ] {
        let page = catalog_page(fixture);
        let mut ids: Vec<&str> = page.sections.iter().map(|s| s.id.as_str()).collect();
        let count = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), count);
        for section in &page.sections {
            if let Some(cursor) = &section.next_cursor {
                assert!(!cursor.is_empty());
                assert!(cursor.len() <= catalog_limits::MAX_CURSOR_LEN);
            }
        }
    }
}

#[test]
fn image_ids_resolve_through_the_page_template() {
    let page = catalog_page(include_str!("../fixtures/responses/catalog.home.json"));
    let images = page.images.as_ref().expect("página sem template");
    let artist = &page.section(section_kinds::POPULAR_ARTISTS).unwrap().items[0];
    let url = images
        .url_for(artist.image_id.as_deref().unwrap(), 150)
        .unwrap();
    assert_eq!(url, "https://images.example/images/art/1001/160x160.jpg");
    assert!(!url.contains('?'));
}

#[test]
fn every_catalog_page_declares_a_template_when_items_have_images() {
    for fixture in [
        include_str!("../fixtures/responses/catalog.home.json"),
        include_str!("../fixtures/responses/catalog.artist.json"),
        include_str!("../fixtures/responses/catalog.album.json"),
        include_str!("../fixtures/responses/catalog.playlist.json"),
        include_str!("../fixtures/responses/catalog.more.json"),
    ] {
        let page = catalog_page(fixture);
        let has_image = page
            .sections
            .iter()
            .flat_map(|section| &section.items)
            .chain(page.item.iter())
            .any(|item| item.image_id.is_some());
        assert!(!has_image || page.images.is_some());
    }
}

#[test]
fn artist_page_has_subject_and_ordered_sections() {
    let page = catalog_page(include_str!("../fixtures/responses/catalog.artist.json"));
    let subject = page.item.as_ref().unwrap();
    assert_eq!(subject.item_type, item_types::ARTIST);
    assert_eq!(subject.followers, Some(12345));
    assert!(subject.description.is_some());
    let kinds: Vec<&str> = page.sections.iter().map(|s| s.kind.as_str()).collect();
    assert_eq!(
        kinds,
        [
            section_kinds::TOP_TRACKS,
            section_kinds::ALBUMS,
            section_kinds::LATEST_RELEASE,
            section_kinds::SIMILAR_ARTISTS,
            section_kinds::VIDEOS
        ]
    );
    let top = page.section(section_kinds::TOP_TRACKS).unwrap();
    assert!(top.items.iter().all(|item| item.track_id().is_some()));
    assert!(top.items.iter().any(|item| !item.is_available()));
}

#[test]
fn album_tracks_carry_numbers_and_playable_ids() {
    let page = catalog_page(include_str!("../fixtures/responses/catalog.album.json"));
    let subject = page.item.as_ref().unwrap();
    assert_eq!(subject.item_type, item_types::ALBUM);
    assert_eq!(subject.artist_id.as_deref(), Some("1001"));
    let tracks = page.section(section_kinds::TRACKS).unwrap();
    let numbers: Vec<Option<u32>> = tracks.items.iter().map(|t| t.track_number).collect();
    assert_eq!(numbers, [Some(1), Some(2), Some(3)]);
    let ids: Vec<i64> = tracks.items.iter().filter_map(|t| t.track_id()).collect();
    assert_eq!(ids, [3001, 3002, 3003]);
    assert_eq!(tracks.total, Some(3));
}

#[test]
fn playlist_page_has_subject_and_tracks() {
    let page = catalog_page(include_str!("../fixtures/responses/catalog.playlist.json"));
    assert_eq!(page.item.as_ref().unwrap().item_type, item_types::PLAYLIST);
    assert_eq!(page.section(section_kinds::TRACKS).unwrap().items.len(), 2);
}

#[test]
fn more_page_continues_one_section_without_subject() {
    let page = catalog_page(include_str!("../fixtures/responses/catalog.more.json"));
    assert!(page.item.is_none());
    assert_eq!(page.sections.len(), 1);
    let section = &page.sections[0];
    assert_eq!(section.id, "popular_artists");
    assert!(!section.has_more());
    assert_eq!(section.total, Some(5));
}

#[test]
fn mute_set_request_and_response_are_typed() {
    assert_eq!(methods::MUTE_SET, "mute.set");
    let Message::Request(request) =
        Message::parse(include_str!("../fixtures/requests/mute.set.json")).unwrap()
    else {
        panic!("fixture não é request");
    };
    assert_eq!(request.method, methods::MUTE_SET);
    let params: talune_protocol::payloads::MuteSetParams =
        serde_json::from_value(request.params).unwrap();
    assert!(params.muted);

    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/mute.set.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    assert_eq!(response.method.as_deref(), Some(methods::MUTE_SET));
    let snapshot: StatusSnapshot = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(snapshot.muted, Some(true));
}

#[test]
fn play_with_index_is_typed() {
    let Message::Request(request) =
        Message::parse(include_str!("../fixtures/requests/play.json")).unwrap()
    else {
        panic!("fixture não é request");
    };
    assert_eq!(request.method, methods::PLAY);
    let params: talune_protocol::payloads::PlayParams =
        serde_json::from_value(request.params).unwrap();
    assert_eq!(params.index, Some(0));
}

#[test]
fn hello_announces_qualities_and_repeat_modes() {
    let Message::Hello(hello) =
        Message::parse(include_str!("../fixtures/hello-server.json")).unwrap()
    else {
        panic!("fixture não é hello");
    };
    let qualities = hello.qualities.expect("qualities ausente");
    assert_eq!(qualities.len(), 4);
    assert_eq!(qualities[0].id, "LOW");
    assert_eq!(qualities[0].tier, "lossy");
    assert_eq!(qualities[2].id, "LOSSLESS");
    assert_eq!(qualities[2].tier, "lossless");

    let modes = hello.repeat_modes.expect("repeat_modes ausente");
    assert_eq!(modes, vec!["Off", "All", "One"]);
}

#[test]
fn status_snapshot_parses_mute_quality_requested_and_lock() {
    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/status.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    let snapshot: StatusSnapshot = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(snapshot.muted, Some(false));
    assert_eq!(snapshot.quality_requested.as_deref(), Some("LOSSLESS"));
    assert_eq!(snapshot.volume_locked, Some(false));
    assert_eq!(snapshot.volume_lock_reason, None);
    assert_eq!(snapshot.saved, Some(false));
}

#[test]
fn playback_state_parses_volume_and_mute() {
    let state = event(include_str!("../fixtures/events/playback.state.json"));
    let payload: PlaybackState = state.payload().unwrap();
    assert_eq!(payload.volume, Some(0.8));
    assert_eq!(payload.muted, Some(false));
}

#[test]
fn catalog_request_fixtures_are_typed() {
    let home: CatalogHomeParams = serde_json::from_value(catalog_request_params(
        include_str!("../fixtures/requests/catalog.home.json"),
        methods::CATALOG_HOME,
    ))
    .unwrap();
    assert_eq!(home.limit, Some(20));
    assert_eq!(home.locale.as_deref(), Some("pt-BR"));
    assert_eq!(home.feed.as_deref(), Some(catalog_feeds::FOR_YOU));
    assert_eq!(home.seed, None);
    for (fixture, method) in [
        (
            include_str!("../fixtures/requests/catalog.artist.json"),
            methods::CATALOG_ARTIST,
        ),
        (
            include_str!("../fixtures/requests/catalog.album.json"),
            methods::CATALOG_ALBUM,
        ),
        (
            include_str!("../fixtures/requests/catalog.playlist.json"),
            methods::CATALOG_PLAYLIST,
        ),
    ] {
        let params: CatalogDetailParams =
            serde_json::from_value(catalog_request_params(fixture, method)).unwrap();
        assert!(!params.id.is_empty());
    }
    let more: CatalogMoreParams = serde_json::from_value(catalog_request_params(
        include_str!("../fixtures/requests/catalog.more.json"),
        methods::CATALOG_MORE,
    ))
    .unwrap();
    assert_eq!(more.cursor, "cur-popular-1");
    assert_eq!(more.limit, Some(50));
}

#[test]
fn catalog_home_params_may_be_empty() {
    let params: CatalogHomeParams = serde_json::from_value(json!({})).unwrap();
    assert_eq!(params, CatalogHomeParams::default());
    assert_eq!(params.feed, None);
    let encoded = serde_json::to_value(&params).unwrap();
    assert_eq!(encoded, json!({}));
}

#[test]
fn catalog_feeds_are_closed_and_never_normalized() {
    assert_eq!(catalog_feeds::ALL, &["for_you", "editorial", "uploads"]);
    assert!(catalog_feeds::is_known(catalog_feeds::FOR_YOU));
    assert!(catalog_feeds::is_known(catalog_feeds::EDITORIAL));
    assert!(catalog_feeds::is_known(catalog_feeds::UPLOADS));
    assert!(!catalog_feeds::is_known("future"));

    let params: CatalogHomeParams = serde_json::from_value(json!({ "feed": "future" })).unwrap();
    assert_eq!(params.feed.as_deref(), Some("future"));
    let encoded = serde_json::to_value(&params).unwrap();
    assert_eq!(encoded, json!({ "feed": "future" }));
}

#[test]
fn editorial_home_fixture_uses_compact_and_recently_played() {
    let page: CatalogPage = serde_json::from_value(catalog_result(include_str!(
        "../fixtures/responses/catalog.home.editorial.json"
    )))
    .unwrap();
    let recent = page
        .section("staff_picks.recently_played")
        .expect("recente");
    assert_eq!(recent.kind, section_kinds::RECENTLY_PLAYED);
    assert_eq!(recent.layout.as_deref(), Some(section_layouts::COMPACT));
    assert_eq!(recent.items.len(), 2);
    let picks = page.section("staff_picks.albums").expect("editorial");
    assert_eq!(picks.layout.as_deref(), Some(section_layouts::GRID));
    assert_eq!(picks.next_cursor.as_deref(), Some("cur-staff-1"));
}

#[test]
fn catalog_errors_use_existing_codes() {
    let unauthorized = catalog_error(include_str!(
        "../fixtures/responses/catalog.playlist.unauthorized.json"
    ));
    assert_eq!(unauthorized.code, error_codes::UNAUTHORIZED);
    assert!(unauthorized.retryable);
    let cursor = catalog_error(include_str!(
        "../fixtures/responses/catalog.more.invalid_cursor.json"
    ));
    assert_eq!(cursor.code, error_codes::INVALID_REQUEST);
    assert!(!cursor.retryable);
    let limited = catalog_error(include_str!(
        "../fixtures/responses/catalog.home.rate_limited.json"
    ));
    assert_eq!(limited.code, error_codes::RATE_LIMITED);
    assert!(limited.retryable);
    assert_eq!(limited.details["retry_after_seconds"], 5);
}

#[test]
fn catalog_page_ignores_unknown_types_kinds_and_fields() {
    let page: CatalogPage = serde_json::from_value(json!({
        "sections": [{
            "id": "futuro",
            "kind": "kind_do_futuro",
            "title": "Futuro",
            "layout": "carousel",
            "future_field": true,
            "items": [{
                "type": "mix_futuro",
                "id": "abc",
                "title": "Mix",
                "future_field": 1
            }]
        }],
        "audience": "family",
        "future_field": {}
    }))
    .unwrap();
    let section = &page.sections[0];
    assert_eq!(section.kind, "kind_do_futuro");
    assert_eq!(section.layout.as_deref(), Some("carousel"));
    assert_eq!(section.items[0].item_type, "mix_futuro");
    assert_eq!(section.items[0].track_id(), None);
    assert!(page.is_guest());
}

#[test]
fn minimal_catalog_page_parses() {
    let page: CatalogPage = serde_json::from_value(json!({"sections": []})).unwrap();
    assert!(page.sections.is_empty());
    assert_eq!(page.images, None);
    let encoded = serde_json::to_value(&page).unwrap();
    assert_eq!(encoded, json!({"sections": []}));
}

#[test]
fn item_quality_reuses_the_open_quality_code() {
    let item: CatalogItem = serde_json::from_value(json!({
        "type": "album",
        "id": "1",
        "title": "Album",
        "quality": "MEGA_LOSSLESS"
    }))
    .unwrap();
    assert_eq!(
        item.quality,
        Some(Quality::Unknown("MEGA_LOSSLESS".to_owned()))
    );
}

#[test]
fn search_result_may_carry_catalog_sections() {
    let result = catalog_result(include_str!("../fixtures/responses/search.sections.json"));
    assert_eq!(result["query"], "alfa");
    assert_eq!(result["total"], 2);
    let sections: Vec<CatalogSection> = serde_json::from_value(result["sections"].clone()).unwrap();
    let kinds: Vec<&str> = sections.iter().map(|s| s.kind.as_str()).collect();
    assert_eq!(kinds, [section_kinds::ARTISTS, section_kinds::TRACKS]);
}

#[test]
fn search_result_without_sections_still_parses() {
    let result = catalog_result(include_str!("../fixtures/responses/search.json"));
    assert!(result.get("sections").is_none());
}

#[test]
fn catalog_fixtures_carry_no_secrets() {
    for fixture in [
        include_str!("../fixtures/responses/catalog.home.json"),
        include_str!("../fixtures/responses/catalog.home.user.json"),
        include_str!("../fixtures/responses/catalog.artist.json"),
        include_str!("../fixtures/responses/catalog.album.json"),
        include_str!("../fixtures/responses/catalog.playlist.json"),
        include_str!("../fixtures/responses/catalog.more.json"),
        include_str!("../fixtures/responses/search.sections.json"),
    ] {
        let lowered = fixture.to_lowercase();
        for forbidden in ["token", "jwt", "signature", "x-amz", "expires=", "bearer"] {
            assert!(!lowered.contains(forbidden), "fixture contém {forbidden}");
        }
    }
}

#[test]
fn playback_state_fixture_carries_position_and_duration() {
    let state: PlaybackState = event(include_str!("../fixtures/events/playback.state.json"))
        .payload()
        .unwrap();
    assert_eq!(state.position_ms, Some(42_000));
    assert_eq!(state.duration_ms, Some(215_000));
    assert_eq!(state.buffering, Some(true));
}

#[test]
fn library_query_request_is_typed() {
    let Message::Request(request) =
        Message::parse(include_str!("../fixtures/requests/library.query.json")).unwrap()
    else {
        panic!("fixture não é request");
    };
    assert_eq!(request.method, methods::LIBRARY_QUERY);
    let params: LibraryQueryParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.kind, library_kinds::ALBUMS);
    assert_eq!(params.limit(), 2);
    assert_eq!(params.offset(), 0);
    assert_eq!(params.sort(), library_sorts::ADDED);
    assert_eq!(params.sort, Some(library_sorts::ADDED.to_owned()));
}

#[test]
fn library_query_defaults_match_the_contract() {
    let params: LibraryQueryParams = serde_json::from_value(json!({"kind": "tracks"})).unwrap();
    assert_eq!(params.limit(), library_limits::DEFAULT);
    assert_eq!(params.offset(), 0);
    assert_eq!(params.sort(), library_sorts::ADDED);
    let encoded = serde_json::to_value(&params).unwrap();
    assert_eq!(encoded, json!({"kind": "tracks"}));
}

#[test]
fn unknown_library_sort_degrades_to_added() {
    let params: LibraryQueryParams =
        serde_json::from_value(json!({"kind": "tracks", "sort": "downloads"})).unwrap();
    assert_eq!(params.sort(), library_sorts::ADDED);
    assert_eq!(params.sort, Some("downloads".to_owned()));
}

#[test]
fn library_query_response_is_typed() {
    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/library.query.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    assert_eq!(response.method.as_deref(), Some(methods::LIBRARY_QUERY));
    let result: LibraryQueryResult = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(result.total, 2);
    assert_eq!(result.items.len(), 2);
    assert!(result
        .items
        .iter()
        .all(|item| item.item_type == item_types::ALBUM));
    assert_eq!(result.items[0].track_id(), None);
}

#[test]
fn library_kind_maps_to_the_singular_item_type() {
    assert_eq!(library_kinds::item_type("albums"), Some(item_types::ALBUM));
    assert_eq!(
        library_kinds::item_type("artists"),
        Some(item_types::ARTIST)
    );
    assert_eq!(library_kinds::item_type("tracks"), Some(item_types::TRACK));
    assert_eq!(
        library_kinds::item_type("playlists"),
        Some(item_types::PLAYLIST)
    );
    assert_eq!(
        library_kinds::item_type("favorites"),
        Some(item_types::TRACK)
    );
    assert_eq!(library_kinds::item_type("future"), None);
}

#[test]
fn search_params_default_to_catalog_relevance_and_every_type() {
    let params: SearchParams = serde_json::from_value(json!({"query": "bob"})).unwrap();
    assert_eq!(params.limit(), search_limits::DEFAULT);
    assert_eq!(params.scope(), search_scopes::CATALOG);
    assert_eq!(params.sort(), search_sorts::RELEVANCE);
    assert!(!params.reverse);
    assert!(params.types.is_empty());
    assert_eq!(params.filters, None);
    assert_eq!(
        serde_json::to_value(&params).unwrap(),
        json!({"query": "bob", "reverse": false})
    );
}

#[test]
fn search_catalog_fixture_is_typed() {
    let Message::Request(request) =
        Message::parse(include_str!("../fixtures/requests/search.catalog.json")).unwrap()
    else {
        panic!("fixture não é request");
    };
    assert_eq!(request.method, methods::SEARCH);
    let params: SearchParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.query, "alfa");
    assert_eq!(params.limit(), 10);
    assert_eq!(params.scope(), search_scopes::CATALOG);
    assert_eq!(
        params.types,
        [
            search_types::TRACKS.to_owned(),
            search_types::ARTISTS.to_owned()
        ]
    );
    assert_eq!(params.sort(), search_sorts::RELEVANCE);
    assert!(!params.reverse);
    assert!(params.filters.is_none());
}

#[test]
fn search_library_fixture_is_typed() {
    let Message::Request(request) =
        Message::parse(include_str!("../fixtures/requests/search.library.json")).unwrap()
    else {
        panic!("fixture não é request");
    };
    assert_eq!(request.method, methods::SEARCH);
    let params: SearchParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.query, "bob");
    assert_eq!(params.limit(), 25);
    assert_eq!(params.scope(), search_scopes::LIBRARY);
    assert_eq!(params.sort(), search_sorts::LISTEN);
    assert!(params.reverse);
    assert_eq!(params.types.len(), search_types::ALL.len());
    let filters = params.filters.expect("filtros ausentes");
    assert_eq!(filters.favorites, Some(true));
    assert!(filters.downloaded());
    assert!(filters.hires());
    assert_eq!(filters.label.as_deref(), Some("Columbia"));
    assert_eq!(filters.artist_id.as_deref(), Some("80"));
    assert_eq!(filters.genre.as_deref(), Some("rock"));
}

#[test]
fn unknown_search_scope_and_sort_are_preserved_and_rejected_by_is_known() {
    let params: SearchParams =
        serde_json::from_value(json!({"query": "bob", "scope": "future", "sort": "downloads"}))
            .unwrap();
    assert_eq!(params.scope, Some("future".to_owned()));
    assert_eq!(params.sort, Some("downloads".to_owned()));
    assert_eq!(params.scope(), "future");
    assert_eq!(params.sort(), "downloads");
    assert!(!search_scopes::is_known(params.scope()));
    assert!(!search_sorts::is_known(params.sort()));
    assert!(search_sorts::is_known(search_sorts::LISTEN));
    assert_eq!(search_scopes::ALL.len(), 2);
    assert_eq!(search_sorts::LIBRARY.len(), 8);
    assert_eq!(search_limits::MAX, 100);
}

#[test]
fn search_filters_ignore_unknown_keys_and_flags_default_off() {
    let filters: SearchFilters =
        serde_json::from_value(json!({"future_filter": true, "label": "ECM"})).unwrap();
    assert!(!filters.downloaded());
    assert!(!filters.hires());
    assert_eq!(filters.favorites, None);
    assert_eq!(filters.label.as_deref(), Some("ECM"));
    assert_eq!(filters.artist_id, None);
    assert_eq!(filters.genre, None);
}

#[test]
fn search_fixtures_carry_the_typed_result_shape() {
    let catalog = catalog_result(include_str!("../fixtures/responses/search.catalog.json"));
    assert_eq!(catalog["top"]["kind"], "Artist");
    assert_eq!(catalog["tracks"][0]["kind"], "Track");
    assert_eq!(catalog["total_tracks"], 1);
    assert_eq!(catalog["total_albums"], 0);
    assert_eq!(catalog["artists"][0]["id"], "1001");
    assert!(catalog.get("query").is_none());

    let library = catalog_result(include_str!("../fixtures/responses/search.library.json"));
    assert_eq!(library["top"]["id"], "11343638");
    assert_eq!(library["tracks"].as_array().unwrap().len(), 2);
    assert_eq!(library["albums"][0]["kind"], "Album");
    assert_eq!(library["artists"][0]["title"], "Bob Dylan");
    assert_eq!(library["tracks"][0]["popularity"], 0.0);
    assert_eq!(library["total_playlists"], 0);
}

#[test]
fn queue_shuffle_params_are_optional() {
    let empty: QueueShuffleParams = serde_json::from_value(json!({})).unwrap();
    assert_eq!(empty.seed, None);
    assert_eq!(empty.pivot, None);

    let params: QueueShuffleParams =
        serde_json::from_value(json!({"seed": 42, "pivot": 2})).unwrap();
    assert_eq!(params.seed, Some(42));
    assert_eq!(params.pivot, Some(Some(2)));
}

#[test]
fn queue_shuffle_explicit_null_pivot_differs_from_absent_pivot() {
    let absent: QueueShuffleParams = serde_json::from_value(json!({"seed": 1})).unwrap();
    let explicit: QueueShuffleParams =
        serde_json::from_value(json!({"seed": 1, "pivot": null})).unwrap();
    assert_eq!(absent.pivot, None);
    assert_eq!(explicit.pivot, Some(None));
    assert_eq!(serde_json::to_value(&absent).unwrap(), json!({"seed": 1}));
    assert_eq!(
        serde_json::to_value(&explicit).unwrap(),
        json!({"seed": 1, "pivot": null})
    );
}

#[test]
fn queue_shuffle_no_pivot_fixture_parses_with_explicit_null() {
    let Message::Request(request) = Message::parse(include_str!(
        "../fixtures/requests/queue.shuffle.no-pivot.json"
    ))
    .unwrap() else {
        panic!("fixture não é request");
    };
    assert_eq!(request.method, methods::QUEUE_SHUFFLE);
    let params: QueueShuffleParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.pivot, Some(None));
}

#[test]
fn quality_tiers_include_hi_res_192() {
    assert_eq!(talune_protocol::quality_tiers::HI_RES_192, "hi_res_192");
    assert!(talune_protocol::quality_tiers::ALL.contains(&"hi_res_192"));
}

#[test]
fn queue_shuffle_fixture_keeps_pivot_first_and_returns_seed() {
    let Message::Request(request) =
        Message::parse(include_str!("../fixtures/requests/queue.shuffle.json")).unwrap()
    else {
        panic!("fixture não é request");
    };
    assert_eq!(request.method, methods::QUEUE_SHUFFLE);
    let params: QueueShuffleParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.seed, Some(42));
    assert_eq!(params.pivot, Some(Some(2)));

    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/queue.shuffle.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    assert_eq!(response.method.as_deref(), Some(methods::QUEUE_SHUFFLE));
    let result: QueueShuffleResult = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(result.tracks.first(), Some(&2));
    assert_eq!(result.index, 0);
    assert_eq!(result.seed, 42);
    assert!(result.shuffled);
}

#[test]
fn queue_unshuffle_returns_original_order_without_seed() {
    let Message::Request(request) =
        Message::parse(include_str!("../fixtures/requests/queue.unshuffle.json")).unwrap()
    else {
        panic!("fixture não é request");
    };
    assert_eq!(request.method, methods::QUEUE_UNSHUFFLE);
    assert_eq!(request.params, json!({}));

    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/queue.unshuffle.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    assert_eq!(response.method.as_deref(), Some(methods::QUEUE_UNSHUFFLE));
    let value = response.result.clone().unwrap();
    assert_eq!(value["seed"], serde_json::Value::Null);
    let result: QueueUnshuffleResult = serde_json::from_value(value).unwrap();
    assert_eq!(result.tracks, vec![1, 2, 3]);
    assert_eq!(result.index, 0);
    assert_eq!(result.seed, None);
    assert!(!result.shuffled);
}

#[test]
fn queue_snapshot_keeps_seed_and_shuffled_optional() {
    let old: QueueSnapshot = serde_json::from_value(json!({"tracks": [1, 2], "index": 1})).unwrap();
    assert_eq!(old.seed, None);
    assert_eq!(old.shuffled, None);
    let value = serde_json::to_value(&old).unwrap();
    assert!(value.get("seed").is_none());
    assert!(value.get("shuffled").is_none());

    let fresh: QueueSnapshot =
        serde_json::from_value(json!({"tracks": [2, 1], "index": 0, "seed": 42, "shuffled": true}))
            .unwrap();
    assert_eq!(fresh.seed, Some(42));
    assert_eq!(fresh.shuffled, Some(true));
}

#[test]
fn queue_fixture_v1_9_still_parses_the_old_shape() {
    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/queue.get.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    let snapshot: QueueSnapshot = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(snapshot.tracks, vec![1, 2]);
    assert_eq!(snapshot.index, 0);
    assert_eq!(snapshot.seed, None);
    assert_eq!(snapshot.shuffled, None);
}

#[test]
fn repeat_set_only_accepts_the_repeat_modes() {
    let Message::Request(request) =
        Message::parse(include_str!("../fixtures/requests/repeat.set.json")).unwrap()
    else {
        panic!("fixture não é request");
    };
    assert_eq!(request.method, methods::REPEAT_SET);
    let params: RepeatSetParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.mode, "All");
    assert!(params.is_known_mode());

    let unknown: RepeatSetParams = serde_json::from_value(json!({"mode": "Off"})).unwrap();
    assert!(unknown.is_known_mode());
    let one: RepeatSetParams = serde_json::from_value(json!({"mode": "One"})).unwrap();
    assert!(one.is_known_mode());

    let lower: RepeatSetParams = serde_json::from_value(json!({"mode": "all"})).unwrap();
    assert!(!lower.is_known_mode());
    let legacy: RepeatSetParams = serde_json::from_value(json!({"mode": "off"})).unwrap();
    assert!(!legacy.is_known_mode());
    assert!(serde_json::from_value::<RepeatSetParams>(json!({})).is_err());
    assert!(serde_json::from_value::<RepeatSetParams>(json!({"mode": 1})).is_err());

    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/repeat.set.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    assert_eq!(response.method.as_deref(), Some(methods::REPEAT_SET));
    assert!(response.is_valid());
    assert_eq!(response.result.unwrap(), json!({}));

    let Message::Response(invalid) = Message::parse(include_str!(
        "../fixtures/responses/repeat.set.invalid.json"
    ))
    .unwrap() else {
        panic!("fixture não é resposta");
    };
    assert_eq!(invalid.method.as_deref(), Some(methods::REPEAT_SET));
    assert_eq!(invalid.error.unwrap().code, error_codes::INVALID_REQUEST);
    let state: PlaybackState = event(include_str!(
        "../fixtures/events/playback.state.repeat.json"
    ))
    .payload()
    .unwrap();
    assert_eq!(state.repeat.as_deref(), Some("All"));
}

#[test]
fn playback_state_without_repeat_keeps_none() {
    let state: PlaybackState = event(include_str!("../fixtures/events/playback.state.json"))
        .payload()
        .unwrap();
    assert_eq!(state.repeat, None);
    let value = serde_json::to_value(&state).unwrap();
    assert!(value.get("repeat").is_none());
}

#[test]
fn track_detail_fixture_is_typed() {
    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/track.detail.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    assert_eq!(response.method.as_deref(), Some(methods::TRACK));
    let detail: TrackDetail = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(detail.id, 1);
    assert_eq!(detail.title.as_deref(), Some("Faixa"));
    assert_eq!(detail.artist.as_deref(), Some("Artista, Convidado"));
    assert_eq!(detail.album.as_deref(), Some("Álbum"));
    assert_eq!(detail.album_id.as_deref(), Some("100"));
    assert_eq!(detail.artists.len(), 2);
    assert_eq!(detail.artists[0].id, "10");
    assert_eq!(detail.artists[1].name, "Convidado");
    assert_eq!(detail.image_id.as_deref(), Some("aa-bb-cc"));
    assert_eq!(detail.duration_ms, Some(215000));
    assert!(detail.images.is_some());
}

#[test]
fn track_result_1_12_still_parses_without_a_table_key() {
    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/track.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    let detail: TrackDetail = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(detail.id, 1);
    assert_eq!(detail.title.as_deref(), Some("Track"));
    assert_eq!(detail.artist, None);
    assert!(detail.artists.is_empty());
    assert_eq!(detail.images, None);
}

#[test]
fn status_output_fixture_carries_negotiated_format_and_fallback() {
    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/status.output.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    assert_eq!(response.method.as_deref(), Some(methods::STATUS));
    let snapshot: StatusSnapshot = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(snapshot.repeat, "Off");
    let output: NegotiatedFormat = snapshot.output.expect("output");
    assert_eq!(output.sample_rate, 48000);
    assert_eq!(output.channels, 2);
    assert_eq!(output.bits, 24);
    assert_eq!(output.valid_bits, 24);
    assert_eq!(snapshot.converted, Some(true));
    let fallback: FallbackInfo = snapshot.fallback.expect("fallback");
    assert_eq!(fallback.requested_mode, "exclusive");
    assert_eq!(fallback.mode, "shared");
    assert_eq!(fallback.code, "format_unsupported");
}

#[test]
fn status_without_output_keeps_none() {
    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/status.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    assert_eq!(response.method.as_deref(), Some(methods::STATUS));
    let snapshot: StatusSnapshot = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(snapshot.output, None);
    assert_eq!(snapshot.converted, None);
    assert_eq!(snapshot.fallback, None);
}

#[test]
fn track_started_meta_fixture_carries_optional_metadata() {
    let started: TrackStarted = event(include_str!("../fixtures/events/track.started.meta.json"))
        .payload()
        .unwrap();
    assert_eq!(started.title.as_deref(), Some("Faixa"));
    assert_eq!(started.artist.as_deref(), Some("Artista"));
    assert_eq!(started.album.as_deref(), Some("Álbum"));
    assert_eq!(started.image_id.as_deref(), Some("aa-bb-cc"));
    assert_eq!(started.duration_ms, Some(215000));
    assert_eq!(started.output, None);
}

#[test]
fn track_started_output_fixture_carries_negotiated_format_and_fallback() {
    let started: TrackStarted = event(include_str!("../fixtures/events/track.started.output.json"))
        .payload()
        .unwrap();
    assert_eq!(started.output.as_ref().map(|o| o.sample_rate), Some(48000));
    assert_eq!(started.converted, Some(true));
    assert_eq!(
        started.fallback.as_ref().map(|f| f.code.as_str()),
        Some("format_unsupported")
    );
}

#[test]
fn queue_shuffle_scope_requires_a_known_kind() {
    let Message::Request(request) = Message::parse(include_str!(
        "../fixtures/requests/queue.shuffle.scope.albums.json"
    ))
    .unwrap() else {
        panic!("fixture não é request");
    };
    assert_eq!(request.method, methods::QUEUE_SHUFFLE);
    let params: QueueShuffleParams = serde_json::from_value(request.params).unwrap();
    let scope = params.scope.expect("scope");
    assert_eq!(scope.kind, queue_scope_kinds::ALBUMS);
    assert!(scope.is_known_kind());

    let unknown: QueueShuffleParams =
        serde_json::from_value(json!({"scope": {"kind": "mixes"}})).unwrap();
    assert!(!unknown.scope.expect("scope").is_known_kind());

    let plain: QueueShuffleParams =
        serde_json::from_value(json!({"seed": 42, "pivot": 2})).unwrap();
    assert_eq!(plain.scope, None);
}

#[test]
fn queue_shuffle_scope_container_needs_a_container_kind() {
    let Message::Request(request) = Message::parse(include_str!(
        "../fixtures/requests/queue.shuffle.scope.container.json"
    ))
    .unwrap() else {
        panic!("fixture não é request");
    };
    let params: QueueShuffleParams = serde_json::from_value(request.params).unwrap();
    let scope = params.scope.expect("scope");
    assert_eq!(scope.kind, queue_scope_kinds::ARTISTS);
    assert_eq!(scope.container, Some(1001));
    assert!(scope.needs_container_kind());
    assert!(scope.is_valid());

    let tracks: QueueShuffleScope =
        serde_json::from_value(json!({"kind": "tracks", "container": 7})).unwrap();
    assert!(!tracks.needs_container_kind());
    assert!(!tracks.is_valid());
    assert!(tracks.is_known_kind());

    let favorites: QueueShuffleScope =
        serde_json::from_value(json!({"kind": "favorites"})).unwrap();
    assert!(favorites.is_valid());
    assert_eq!(favorites.container, None);
    assert_eq!(
        serde_json::to_value(&favorites).unwrap(),
        json!({"kind": "favorites"})
    );
}

#[test]
fn queue_snapshot_scope_fixture_round_trips() {
    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/queue.get.scope.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    let snapshot: QueueSnapshot = serde_json::from_value(response.result.unwrap()).unwrap();
    let source = snapshot.source.as_ref().expect("source");
    assert_eq!(source.item_id.as_deref(), Some("2001"));
    let scope = snapshot.scope.expect("scope");
    assert_eq!(scope.kind, queue_scope_kinds::ALBUMS);
    assert_eq!(scope.seed, Some(7));
}

#[test]
fn auth_status_profile_is_typed_and_optional() {
    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/auth.status.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    let auth: AuthState = serde_json::from_value(response.result.unwrap()).unwrap();
    let profile = auth.profile.expect("profile");
    assert_eq!(profile.username.as_deref(), Some("ouvinte42"));
    assert_eq!(profile.display_name.as_deref(), Some("Ouvinte Silva"));
    assert_eq!(profile.email.as_deref(), Some("ouvinte42@example.invalid"));
    assert_eq!(profile.email_verified, Some(true));

    let legacy: AuthState = serde_json::from_value(json!({"logged_in": false})).unwrap();
    assert_eq!(legacy.profile, None);
    assert_eq!(
        serde_json::to_value(&legacy).unwrap(),
        json!({"logged_in": false})
    );
}

#[test]
fn user_profile_roundtrips_absent_partial_and_complete() {
    let absent = AuthState {
        logged_in: false,
        ..AuthState::default()
    };
    let encoded = serde_json::to_value(&absent).unwrap();
    assert!(encoded.get("profile").is_none());
    assert_eq!(
        serde_json::from_value::<AuthState>(encoded).unwrap(),
        absent
    );

    let partial = AuthState {
        logged_in: true,
        profile: Some(UserProfile {
            username: Some("ouvinte42".to_owned()),
            ..UserProfile::default()
        }),
        ..AuthState::default()
    };
    let encoded = serde_json::to_value(&partial).unwrap();
    assert_eq!(encoded["profile"], json!({"username": "ouvinte42"}));
    assert_eq!(
        serde_json::from_value::<AuthState>(encoded).unwrap(),
        partial
    );

    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/auth.complete.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    let auth: AuthState = serde_json::from_value(response.result.clone().unwrap()).unwrap();
    let profile = auth.profile.as_ref().expect("profile");
    assert_eq!(profile.first_name.as_deref(), Some("Ouvinte"));
    assert_eq!(profile.last_name.as_deref(), Some("Silva"));
    assert_eq!(profile.artist_id.as_deref(), Some("artist-0007"));
    let changed: AuthChanged = serde_json::from_value(json!({
        "state": "logged_in",
        "auth": response.result.unwrap(),
    }))
    .unwrap();
    assert_eq!(changed.auth, Some(auth));
}

#[test]
fn auth_changed_logged_in_fixture_carries_profile() {
    let changed: AuthChanged = event(include_str!(
        "../fixtures/events/auth.changed.logged_in.json"
    ))
    .payload()
    .unwrap();
    let auth = changed.auth.expect("auth");
    assert!(auth.logged_in);
    let profile = auth.profile.expect("profile");
    assert_eq!(profile.display_name.as_deref(), Some("Ouvinte Silva"));
}

#[test]
fn auth_fixtures_carry_no_secrets() {
    for fixture in [
        include_str!("../fixtures/responses/auth.status.json"),
        include_str!("../fixtures/responses/auth.complete.json"),
        include_str!("../fixtures/events/auth.changed.logged_in.json"),
    ] {
        let lowered = fixture.to_lowercase();
        for forbidden in [
            "token",
            "jwt",
            "signature",
            "x-amz",
            "bearer",
            "device_code",
            "code_verifier",
        ] {
            assert!(!lowered.contains(forbidden), "fixture contém {forbidden}");
        }
    }
}
