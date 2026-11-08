use serde_json::json;
use talune_protocol::payloads::{
    CatalogItem, SettingsGetParams, SettingsSetParams, SettingsValue, VideoGetParams,
    VideoGetResult,
};
use talune_protocol::{
    capabilities, cover_settings, error_codes, methods, video_limits, Message, PROTOCOL_MINOR,
};

const REQUEST: &str = include_str!("../fixtures/requests/video.get.json");
const RESPONSE: &str = include_str!("../fixtures/responses/video.get.json");
const RESPONSE_NOT_FOUND: &str = include_str!("../fixtures/responses/video.get.not_found.json");
const SETTINGS_GET_REQUEST: &str =
    include_str!("../fixtures/requests/settings.get.cover_quality.json");
const SETTINGS_GET_RESPONSE: &str =
    include_str!("../fixtures/responses/settings.get.cover_quality.json");
const SETTINGS_SET_REQUEST: &str =
    include_str!("../fixtures/requests/settings.set.cover_animated.json");
const SETTINGS_SET_RESPONSE: &str =
    include_str!("../fixtures/responses/settings.set.cover_animated.json");
const SETTINGS_SET_INVALID: &str =
    include_str!("../fixtures/responses/settings.set.cover_quality.invalid.json");
const ALBUM: &str = include_str!("../fixtures/responses/catalog.album.video_cover.json");

#[test]
fn wire_is_1_18() {
    assert_eq!(PROTOCOL_MINOR, 18);
}

#[test]
fn video_request_and_response_are_typed() {
    let Message::Request(request) = Message::parse(REQUEST).unwrap() else {
        panic!("request esperado");
    };
    assert_eq!(request.method, methods::VIDEO_GET);
    let params: VideoGetParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.video_id, "aa/bb/cc");
    assert!(video_limits::is_video_id(&params.video_id));

    let Message::Response(response) = Message::parse(RESPONSE).unwrap() else {
        panic!("response esperado");
    };
    assert!(response.is_valid());
    let result: VideoGetResult = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(result.mime, "video/mp4");
    assert!(!result.data_base64.is_empty());

    let Message::Response(response) = Message::parse(RESPONSE_NOT_FOUND).unwrap() else {
        panic!("response esperado");
    };
    assert_eq!(response.error.unwrap().code, error_codes::NOT_FOUND);
}

#[test]
fn capabilities_and_methods_are_announced() {
    assert!(capabilities::ALL.contains(&capabilities::VIDEOS));
    assert!(capabilities::ALL.contains(&capabilities::SETTINGS));
    assert!(methods::ALL.contains(&methods::VIDEO_GET));
}

#[test]
fn video_ids_follow_the_template_rule_and_refuse_tickets_and_urls() {
    for good in ["aa/bb/cc", "a", "1a2b/3c4d/5e6f/7a8b/9c0d"] {
        assert!(video_limits::is_video_id(good), "{good}");
    }
    for bad in [
        "",
        "t:00112233445566778899aabbccddeeff",
        "aa//bb",
        "aa/../bb",
        "aa-bb",
        "aa/bb.mp4",
        "https://resources.tidal.com/videos/a/b/640x640.mp4",
        "aa/bb?token=x",
    ] {
        assert!(!video_limits::is_video_id(bad), "{bad}");
    }
    assert!(!video_limits::is_video_id(&"a".repeat(257)));
}

#[test]
fn video_size_ladder_is_closed_and_byte_limit_is_four_mib() {
    assert_eq!(video_limits::SIZES, &[80, 160, 320, 640, 750, 1280]);
    for size in video_limits::SIZES {
        assert!(video_limits::is_size(*size));
    }
    for size in [0, 480, 1080, 1500] {
        assert!(!video_limits::is_size(size));
    }
    assert_eq!(video_limits::MAX_BYTES, 4 * 1024 * 1024);
}

const _: () = assert!(video_limits::MAX_BYTES * 4 / 3 + 1024 < talune_protocol::MAX_FRAME_BYTES);
const _: () = assert!(cover_settings::DEFAULT_ANIMATED);

#[test]
fn cover_settings_names_are_closed() {
    assert_eq!(cover_settings::KEY_QUALITY, "cover.quality");
    assert_eq!(cover_settings::KEY_ANIMATED, "cover.animated");
    assert_eq!(
        cover_settings::QUALITIES,
        &["economy", "standard", "high", "maximum"]
    );
    assert_eq!(cover_settings::DEFAULT_QUALITY, "standard");
    assert!(cover_settings::is_key("cover.quality"));
    assert!(!cover_settings::is_key("theme"));
    assert!(cover_settings::is_quality("high"));
    assert!(!cover_settings::is_quality("HIGH"));
    assert!(!cover_settings::is_quality(""));
}

#[test]
fn settings_fixtures_are_typed() {
    let Message::Request(request) = Message::parse(SETTINGS_GET_REQUEST).unwrap() else {
        panic!("request esperado");
    };
    assert_eq!(request.method, methods::SETTINGS_GET);
    let params: SettingsGetParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.key, cover_settings::KEY_QUALITY);

    let Message::Response(response) = Message::parse(SETTINGS_GET_RESPONSE).unwrap() else {
        panic!("response esperado");
    };
    let value: SettingsValue = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(value.value, json!(cover_settings::DEFAULT_QUALITY));

    let Message::Request(request) = Message::parse(SETTINGS_SET_REQUEST).unwrap() else {
        panic!("request esperado");
    };
    let params: SettingsSetParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.key, cover_settings::KEY_ANIMATED);
    assert_eq!(params.value, json!(false));

    let Message::Response(response) = Message::parse(SETTINGS_SET_RESPONSE).unwrap() else {
        panic!("response esperado");
    };
    let value: SettingsValue = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(value.value, json!(false));

    let Message::Response(response) = Message::parse(SETTINGS_SET_INVALID).unwrap() else {
        panic!("response esperado");
    };
    assert_eq!(response.error.unwrap().code, error_codes::INVALID_REQUEST);
}

#[test]
fn album_item_carries_video_cover_id_and_old_json_still_parses() {
    let Message::Response(response) = Message::parse(ALBUM).unwrap() else {
        panic!("response esperado");
    };
    let result = response.result.unwrap();
    let item: CatalogItem = serde_json::from_value(result["item"].clone()).unwrap();
    assert_eq!(item.video_cover_id.as_deref(), Some("vid/2001/aa"));
    assert_eq!(item.image_id.as_deref(), Some("alb/2001"));

    let without: CatalogItem =
        serde_json::from_value(json!({"type": "album", "id": "1", "title": "x"})).unwrap();
    assert_eq!(without.video_cover_id, None);
    let encoded = serde_json::to_value(&without).unwrap();
    assert!(encoded.get("video_cover_id").is_none());
}

#[test]
fn video_fixtures_carry_no_secrets_or_urls() {
    for fixture in [
        REQUEST,
        RESPONSE,
        RESPONSE_NOT_FOUND,
        SETTINGS_GET_REQUEST,
        SETTINGS_GET_RESPONSE,
        SETTINGS_SET_REQUEST,
        SETTINGS_SET_RESPONSE,
        SETTINGS_SET_INVALID,
        ALBUM,
    ] {
        let lowered = fixture.to_lowercase();
        for forbidden in [
            "token=",
            "signature",
            "x-amz",
            "bearer",
            "resources.tidal.com",
        ] {
            assert!(!lowered.contains(forbidden), "fixture contém {forbidden}");
        }
    }
}

#[cfg(feature = "fake")]
mod fake {
    use super::*;
    use talune_protocol::fake::FakeDaemon;
    use talune_protocol::Request;

    fn call(
        daemon: &mut FakeDaemon,
        method: &str,
        params: serde_json::Value,
    ) -> talune_protocol::Response {
        let messages = daemon.handle(Message::Request(Request::new(1, method, params)));
        let Message::Response(response) = messages.into_iter().next().unwrap() else {
            panic!("response esperado");
        };
        response
    }

    #[test]
    fn serves_video_bytes_and_refuses_bad_ids() {
        let mut daemon = FakeDaemon::new();
        let response = call(
            &mut daemon,
            methods::VIDEO_GET,
            json!({"video_id": "aa/bb"}),
        );
        let result: VideoGetResult = serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(result.mime, "video/mp4");
        for params in [
            json!({}),
            json!({"video_id": ""}),
            json!({"video_id": "t:00112233445566778899aabbccddeeff"}),
            json!({"video_id": "https://resources.tidal.com/videos/a/640x640.mp4"}),
        ] {
            let response = call(&mut daemon, methods::VIDEO_GET, params);
            assert_eq!(
                response.error.map(|error| error.code),
                Some(error_codes::INVALID_REQUEST.to_owned())
            );
        }
    }

    #[test]
    fn settings_round_trip_with_defaults_and_validation() {
        let mut daemon = FakeDaemon::new();
        let response = call(
            &mut daemon,
            methods::SETTINGS_GET,
            json!({"key": "cover.quality"}),
        );
        assert_eq!(response.result.unwrap()["value"], "standard");
        let response = call(
            &mut daemon,
            methods::SETTINGS_GET,
            json!({"key": "cover.animated"}),
        );
        assert_eq!(response.result.unwrap()["value"], true);

        let response = call(
            &mut daemon,
            methods::SETTINGS_SET,
            json!({"key": "cover.quality", "value": "maximum"}),
        );
        assert_eq!(response.result.unwrap()["value"], "maximum");
        let response = call(
            &mut daemon,
            methods::SETTINGS_GET,
            json!({"key": "cover.quality"}),
        );
        assert_eq!(response.result.unwrap()["value"], "maximum");

        for params in [
            json!({"key": "cover.quality", "value": "ultra"}),
            json!({"key": "cover.quality", "value": 3}),
            json!({"key": "cover.animated", "value": "yes"}),
        ] {
            let response = call(&mut daemon, methods::SETTINGS_SET, params);
            assert_eq!(
                response.error.map(|error| error.code),
                Some(error_codes::INVALID_REQUEST.to_owned())
            );
        }
        let response = call(
            &mut daemon,
            methods::SETTINGS_SET,
            json!({"key": "theme", "value": "dark"}),
        );
        assert_eq!(
            response.error.map(|error| error.code),
            Some(error_codes::UNSUPPORTED_METHOD.to_owned())
        );
    }
}
