use serde_json::json;
use talune_protocol::payloads::{ImageGetParams, ImageGetResult};
use talune_protocol::{capabilities, error_codes, image_limits, methods, Message};

const REQUEST: &str = include_str!("../fixtures/requests/image.get.json");
const REQUEST_TICKET: &str = include_str!("../fixtures/requests/image.get.ticket.json");
const RESPONSE: &str = include_str!("../fixtures/responses/image.get.json");
const RESPONSE_EXPIRED: &str = include_str!("../fixtures/responses/image.get.ticket_expired.json");

#[test]
fn request_fixtures_are_typed() {
    let Message::Request(request) = Message::parse(REQUEST).unwrap() else {
        panic!("request esperado");
    };
    assert_eq!(request.method, methods::IMAGE_GET);
    let params: ImageGetParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.image_id, "aa/bb/cc");
    assert_eq!(params.size(), image_limits::MAX_SIZE);

    let Message::Request(request) = Message::parse(REQUEST_TICKET).unwrap() else {
        panic!("request esperado");
    };
    let params: ImageGetParams = serde_json::from_value(request.params).unwrap();
    assert!(image_limits::is_ticket(&params.image_id));
    assert_eq!(params.size, None);
    assert_eq!(params.size(), image_limits::MAX_SIZE);
}

#[test]
fn response_fixture_is_typed() {
    let Message::Response(response) = Message::parse(RESPONSE).unwrap() else {
        panic!("response esperado");
    };
    assert!(response.is_valid());
    assert_eq!(response.method.as_deref(), Some(methods::IMAGE_GET));
    let result: ImageGetResult = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(result.mime, "image/png");
    assert!(!result.data_base64.is_empty());
}

#[test]
fn expired_ticket_is_a_typed_not_found() {
    let Message::Response(response) = Message::parse(RESPONSE_EXPIRED).unwrap() else {
        panic!("response esperado");
    };
    assert!(response.is_valid());
    let error = response.error.unwrap();
    assert_eq!(error.code, error_codes::NOT_FOUND);
    assert_eq!(error.details["reason"], "ticket_expired");
}

#[test]
fn images_capability_is_announced() {
    assert!(capabilities::ALL.contains(&capabilities::IMAGES));
    assert!(methods::ALL.contains(&methods::IMAGE_GET));
}

#[test]
fn size_ladder_is_closed() {
    for size in image_limits::SIZES {
        assert!(image_limits::is_size(*size));
    }
    for size in [0, 1, 100, 1500, 4096] {
        assert!(!image_limits::is_size(size));
    }
    assert!(image_limits::is_size(image_limits::DEFAULT_SIZE));
}

#[test]
fn ticket_and_template_ids_are_disjoint() {
    assert!(image_limits::is_ticket(
        "t:00112233445566778899aabbccddeeff"
    ));
    for bad in [
        "",
        "t:",
        "t:00112233445566778899AABBCCDDEEFF",
        "t:00112233445566778899aabbccddee",
        "t:00112233445566778899aabbccddeeffaa",
        "t:00112233445566778899aabbccddeegg",
        "x:00112233445566778899aabbccddeeff",
    ] {
        assert!(!image_limits::is_ticket(bad), "{bad}");
        assert!(!image_limits::is_template_id(bad), "{bad}");
    }
    for good in ["aa/bb/cc", "a", "1a2b/3c4d/5e6f/7a8b/9c0d"] {
        assert!(image_limits::is_template_id(good), "{good}");
        assert!(!image_limits::is_ticket(good), "{good}");
    }
    for bad in [
        "/aa",
        "aa/",
        "aa//bb",
        "aa/../bb",
        "aa-bb",
        "aa/bb.jpg",
        "https://resources.tidal.com/images/a/b/1x1.jpg",
        "aa/bb?token=x",
    ] {
        assert!(!image_limits::is_template_id(bad), "{bad}");
    }
    assert!(!image_limits::is_template_id(&"a".repeat(257)));
    assert!(image_limits::is_template_id(&"a".repeat(256)));
}

#[test]
fn params_omit_absent_size_and_ignore_unknown_fields() {
    let params = ImageGetParams {
        image_id: "aa/bb".into(),
        size: None,
    };
    assert_eq!(
        serde_json::to_value(&params).unwrap(),
        json!({"image_id": "aa/bb"})
    );
    let parsed: ImageGetParams =
        serde_json::from_value(json!({"image_id": "aa/bb", "future": true})).unwrap();
    assert_eq!(parsed, params);
}

#[test]
fn image_fixtures_carry_no_secrets() {
    for fixture in [REQUEST, REQUEST_TICKET, RESPONSE, RESPONSE_EXPIRED] {
        let lowered = fixture.to_lowercase();
        for forbidden in [
            "token=",
            "signature",
            "x-amz",
            "bearer",
            "http://",
            "https://",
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

    fn call(params: serde_json::Value) -> talune_protocol::Response {
        let mut daemon = FakeDaemon::new();
        let messages = daemon.handle(Message::Request(Request::new(
            1,
            methods::IMAGE_GET,
            params,
        )));
        let Message::Response(response) = messages.into_iter().next().unwrap() else {
            panic!("response esperado");
        };
        response
    }

    #[test]
    fn serves_bytes_for_template_and_ticket() {
        for params in [
            json!({"image_id": "aa/bb/cc", "size": 320}),
            json!({"image_id": "t:00112233445566778899aabbccddeeff"}),
        ] {
            let response = call(params);
            let result: ImageGetResult = serde_json::from_value(response.result.unwrap()).unwrap();
            assert_eq!(result.mime, "image/png");
        }
    }

    #[test]
    fn rejects_bad_id_and_size() {
        for params in [
            json!({}),
            json!({"image_id": ""}),
            json!({"image_id": "https://resources.tidal.com/images/a/b/1x1.jpg"}),
            json!({"image_id": "aa/bb", "size": 100}),
            json!({"image_id": "aa/bb", "size": 0}),
        ] {
            let response = call(params);
            assert_eq!(
                response.error.map(|error| error.code),
                Some(error_codes::INVALID_REQUEST.to_owned())
            );
        }
    }
}
