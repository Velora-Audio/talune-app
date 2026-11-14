use serde_json::{json, Value};
use talune_protocol::payloads::{
    DeviceSelectParams, ExclusiveSetParams, MuteSetParams, PlayParams, QualitySetParams,
    QueueSetParams, QueueShuffleParams, RepeatSetParams, SearchParams, SeekParams, VolumeSetParams,
};
use talune_protocol::Message;

fn fixture_params(text: &str) -> Value {
    let Message::Request(request) = Message::parse(text).unwrap() else {
        panic!("fixture não é request");
    };
    request.params
}

fn round_trip<P>(text: &str) -> P
where
    P: serde::Serialize + for<'de> serde::Deserialize<'de> + PartialEq + std::fmt::Debug,
{
    let params = fixture_params(text);
    let typed: P = serde_json::from_value(params).unwrap();
    let encoded = serde_json::to_value(&typed).unwrap();
    let again: P = serde_json::from_value(encoded).unwrap();
    assert_eq!(typed, again);
    typed
}

#[test]
fn play_params_round_trip() {
    let PlayParams {
        tracks,
        index,
        quality,
        device,
        autoplay,
        exclusive,
        start_seconds,
        max_seconds,
        source,
        shuffle,
        scope,
    } = round_trip(include_str!("../fixtures/requests/play.json"));
    assert_eq!(shuffle, None);
    assert_eq!(scope, None);
    assert_eq!(tracks, [1]);
    assert_eq!(index, Some(0));
    assert_eq!(quality.as_deref(), Some("LOSSLESS"));
    assert_eq!(device, None);
    assert_eq!(autoplay, Some(false));
    assert_eq!(exclusive, Some(false));
    assert_eq!(start_seconds, Some(0.0));
    assert_eq!(max_seconds, None);
    assert_eq!(source, None);
}

#[test]
fn play_params_with_source_round_trip() {
    let play = round_trip::<PlayParams>(include_str!("../fixtures/requests/play.source.json"));
    let source = play.source.expect("source");
    assert_eq!(source.kind, "album");
    assert_eq!(source.title, "Desire");
    assert_eq!(source.item_type.as_deref(), Some("album"));
    assert_eq!(source.item_id.as_deref(), Some("7"));
}

#[test]
fn play_params_shuffle_round_trip() {
    let play = round_trip::<PlayParams>(include_str!("../fixtures/requests/play.shuffle.json"));
    assert_eq!(play.shuffle, Some(true));
    assert_eq!(play.index, None);
    assert_eq!(play.tracks, vec![1, 2, 3]);
}

#[test]
fn play_params_without_shuffle_stay_absent() {
    let play = round_trip::<PlayParams>(include_str!("../fixtures/requests/play.json"));
    assert_eq!(play.shuffle, None);
    assert!(serde_json::to_value(&play)
        .unwrap()
        .get("shuffle")
        .is_none());
}

#[test]
fn play_params_scope_round_trip() {
    let play =
        round_trip::<PlayParams>(include_str!("../fixtures/requests/play.scope.albums.json"));
    let scope = play.scope.expect("scope");
    assert_eq!(scope.kind, "albums");
    assert_eq!(scope.container, Some(2001));
    assert!(scope.is_valid());
    assert!(play.tracks.is_empty());

    let shuffled = round_trip::<PlayParams>(include_str!(
        "../fixtures/requests/play.scope.tracks.shuffle.json"
    ));
    assert_eq!(shuffled.shuffle, Some(true));
    let scope = shuffled.scope.expect("scope");
    assert_eq!(scope.kind, "tracks");
    assert_eq!(scope.seed, Some(7));
    assert!(scope.is_valid());
}

#[test]
fn seek_params_round_trip() {
    let seek = round_trip::<SeekParams>(include_str!("../fixtures/requests/seek.json"));
    assert_eq!(seek.seconds, 30.0);
}

#[test]
fn queue_set_params_round_trip() {
    let QueueSetParams {
        tracks,
        index,
        source,
    } = round_trip(include_str!("../fixtures/requests/queue.set.json"));
    assert_eq!(tracks, [1, 2]);
    assert_eq!(index, 0);
    assert_eq!(source, None);
}

#[test]
fn volume_set_params_round_trip() {
    let volume =
        round_trip::<VolumeSetParams>(include_str!("../fixtures/requests/volume.set.json"));
    assert_eq!(volume.volume, 0.8);
    assert_eq!(volume.force, None);
}

#[test]
fn mute_set_params_round_trip() {
    let mute = round_trip::<MuteSetParams>(include_str!("../fixtures/requests/mute.set.json"));
    assert!(mute.muted);
}

#[test]
fn volume_set_force_round_trip() {
    let volume =
        round_trip::<VolumeSetParams>(include_str!("../fixtures/requests/volume.set.force.json"));
    assert_eq!(volume.volume, 0.7);
    assert_eq!(volume.force, Some(true));
}

#[test]
fn quality_set_params_round_trip() {
    let quality =
        round_trip::<QualitySetParams>(include_str!("../fixtures/requests/quality.set.json"));
    assert_eq!(quality.quality, "HI_RES_LOSSLESS");

    let alias =
        round_trip::<QualitySetParams>(include_str!("../fixtures/requests/quality.set.alias.json"));
    assert_eq!(alias.quality, "HI_RES");
}

#[test]
fn repeat_set_params_round_trip() {
    let repeat =
        round_trip::<RepeatSetParams>(include_str!("../fixtures/requests/repeat.set.json"));
    assert_eq!(repeat.mode, "All");
    assert!(repeat.is_known_mode());
}

#[test]
fn queue_shuffle_scope_round_trip() {
    let scoped = round_trip::<QueueShuffleParams>(include_str!(
        "../fixtures/requests/queue.shuffle.scope.tracks.json"
    ));
    let scope = scoped.scope.expect("scope");
    assert_eq!(scope.kind, "tracks");
    assert_eq!(scope.seed, Some(7));
    assert!(scope.is_known_kind());
    assert_eq!(scoped.seed, Some(42));
}

#[test]
fn queue_shuffle_without_scope_still_parses() {
    let plain =
        round_trip::<QueueShuffleParams>(include_str!("../fixtures/requests/queue.shuffle.json"));
    assert_eq!(plain.seed, Some(42));
    assert_eq!(plain.pivot, Some(Some(2)));
    assert_eq!(plain.scope, None);
}

#[test]
fn device_select_params_round_trip() {
    let device =
        round_trip::<DeviceSelectParams>(include_str!("../fixtures/requests/device.select.json"));
    assert_eq!(device.device, None);
    assert_eq!(device, DeviceSelectParams { device: None });
}

#[test]
fn device_select_params_accepts_a_device_name() {
    let typed: DeviceSelectParams =
        serde_json::from_value(json!({"device": "usb-dac-uid"})).unwrap();
    assert_eq!(typed.device.as_deref(), Some("usb-dac-uid"));
    assert_eq!(
        typed,
        DeviceSelectParams {
            device: Some("usb-dac-uid".into())
        }
    );
}

#[test]
fn exclusive_set_params_round_trip() {
    let enabled =
        round_trip::<ExclusiveSetParams>(include_str!("../fixtures/requests/exclusive.set.json"));
    assert!(enabled.enabled);
}

#[test]
fn search_ignores_the_seed_field_without_wire() {
    let params = json!({"query": "alive", "seed": 42, "sort": "random"});
    let typed: SearchParams = serde_json::from_value(params).unwrap();
    assert_eq!(typed.query, "alive");
    let encoded = serde_json::to_value(&typed).unwrap();
    assert!(encoded.get("seed").is_none());
}

#[test]
fn served_quality_fixture_maps_the_resolved_tier() {
    let Message::Event(event) = Message::parse(include_str!(
        "../fixtures/events/track.started.quality.json"
    ))
    .unwrap() else {
        panic!("fixture não é evento");
    };
    let started: talune_protocol::payloads::TrackStarted =
        serde_json::from_value(event.params).unwrap();
    assert_eq!(
        started.quality_tier.as_deref(),
        Some(talune_protocol::quality_tiers::HI_RES)
    );
    assert_eq!(started.quality_label.as_deref(), Some("24-BIT 96KHZ"));
    assert_eq!(started.mode.as_deref(), Some("exclusive"));
    assert!(started.bit_perfect);
}

#[test]
fn status_fixture_carries_the_lossless_resolved_tier() {
    let Message::Response(response) =
        Message::parse(include_str!("../fixtures/responses/status.quality.json")).unwrap()
    else {
        panic!("fixture não é resposta");
    };
    let snapshot: talune_protocol::payloads::StatusSnapshot =
        serde_json::from_value(response.result.expect("result")).unwrap();
    assert_eq!(
        snapshot.quality_tier.as_deref(),
        Some(talune_protocol::quality_tiers::LOSSLESS)
    );
    assert_eq!(snapshot.quality_label.as_deref(), Some("16-BIT 44.1KHZ"));
    assert_eq!(snapshot.volume_forced, Some(false));
}

#[test]
fn track_started_without_served_quality_has_no_tier() {
    let Message::Event(event) =
        Message::parse(include_str!("../fixtures/events/track.started.json")).unwrap()
    else {
        panic!("fixture não é evento");
    };
    let started: talune_protocol::payloads::TrackStarted =
        serde_json::from_value(event.params).unwrap();
    assert_eq!(started.quality_tier, None);
    assert_eq!(started.quality_label, None);
}

#[test]
fn missing_required_params_fail_parsing() {
    assert!(serde_json::from_value::<PlayParams>(json!({"quality": "LOSSLESS"})).is_err());
    assert!(serde_json::from_value::<SeekParams>(json!({})).is_err());
    assert!(serde_json::from_value::<SeekParams>(json!({"seconds": "30"})).is_err());
    assert!(serde_json::from_value::<VolumeSetParams>(json!({"force": true})).is_err());
    assert!(serde_json::from_value::<QualitySetParams>(json!({})).is_err());
    assert!(serde_json::from_value::<ExclusiveSetParams>(json!({})).is_err());
    assert!(serde_json::from_value::<RepeatSetParams>(json!({})).is_err());
}

#[test]
fn unknown_wire_fields_are_ignored() {
    let repeat: RepeatSetParams =
        serde_json::from_value(json!({"mode": "All", "future": true})).unwrap();
    assert!(repeat.is_known_mode());
    let shuffled: QueueShuffleParams =
        serde_json::from_value(json!({"scope": {"kind": "albums", "future": 1}})).unwrap();
    assert!(shuffled.scope.expect("scope").is_known_kind());
    let snapshot: talune_protocol::payloads::TrackStarted = serde_json::from_value(json!({
        "track_id": 1,
        "index": 0,
        "sample_rate": 44100,
        "channels": 2,
        "bits": 16,
        "valid_bits": 16,
        "bit_perfect": false,
        "future_field": {"nested": true}
    }))
    .unwrap();
    assert_eq!(snapshot.track_id, 1);
    assert_eq!(snapshot.title, None);
}
