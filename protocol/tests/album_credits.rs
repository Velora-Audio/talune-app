use serde_json::json;
use talune_protocol::payloads::{AlbumCredits, CatalogCreditsParams};
use talune_protocol::{capabilities, error_codes, methods, Message};

const REQUEST: &str = include_str!("../fixtures/requests/catalog.albumCredits.json");
const RESPONSE: &str = include_str!("../fixtures/responses/catalog.albumCredits.json");
const NOT_FOUND: &str = include_str!("../fixtures/responses/catalog.albumCredits.not_found.json");

#[test]
fn credits_fixtures_are_typed() {
    let Message::Request(request) = Message::parse(REQUEST).unwrap() else {
        panic!("request esperado");
    };
    assert_eq!(request.method, methods::CATALOG_ALBUM_CREDITS);
    let params: CatalogCreditsParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.id, "2001");

    let Message::Response(response) = Message::parse(RESPONSE).unwrap() else {
        panic!("response esperado");
    };
    let credits: AlbumCredits = serde_json::from_value(response.result.unwrap()).unwrap();
    let review = credits.review.expect("review");
    assert_eq!(review.source, "TiVo");
    assert_eq!(credits.roles[0].role, "Producer");
    assert_eq!(credits.roles[0].contributors[0].name, "Produtor Um");
    assert_eq!(credits.roles[1].contributors[0].artist_id, None);
    assert_eq!(credits.tracks[0].track_id, 3001);
    assert!(credits.tracks[1].roles.is_empty());

    let Message::Response(response) = Message::parse(NOT_FOUND).unwrap() else {
        panic!("response esperado");
    };
    assert_eq!(response.error.unwrap().code, error_codes::NOT_FOUND);
}

#[test]
fn capabilities_and_methods_are_announced() {
    assert!(capabilities::ALL.contains(&capabilities::CATALOG_BROWSE));
    assert!(methods::ALL.contains(&methods::CATALOG_ALBUM_CREDITS));
}

#[test]
fn role_names_are_extensible_and_review_can_be_absent() {
    let credits: AlbumCredits = serde_json::from_value(json!({
        "roles": [{"role": "FutureRole", "contributors": [{"name": "Pessoa"}]}],
        "tracks": []
    }))
    .unwrap();
    assert_eq!(credits.roles[0].role, "FutureRole");
    assert_eq!(credits.review, None);
    let encoded = serde_json::to_value(&credits).unwrap();
    assert!(encoded.get("review").is_none());
}

#[test]
fn fixtures_carry_no_secrets() {
    for fixture in [REQUEST, RESPONSE, NOT_FOUND] {
        let lowered = fixture.to_lowercase();
        for forbidden in ["token=", "signature", "x-amz", "bearer", "https://"] {
            assert!(!lowered.contains(forbidden), "fixture contém {forbidden}");
        }
    }
}

#[cfg(feature = "fake")]
mod fake {
    use super::*;
    use talune_protocol::fake::FakeDaemon;
    use talune_protocol::{Request, Response};

    fn call(daemon: &mut FakeDaemon, params: serde_json::Value) -> Response {
        let messages = daemon.handle(Message::Request(Request::new(
            1,
            methods::CATALOG_ALBUM_CREDITS,
            params,
        )));
        let Message::Response(response) = messages.into_iter().next().unwrap() else {
            panic!("response esperado");
        };
        response
    }

    #[test]
    fn serves_credits_and_typed_errors() {
        let mut daemon = FakeDaemon::new();
        let response = call(&mut daemon, json!({"id": "2001"}));
        let credits: AlbumCredits = serde_json::from_value(response.result.unwrap()).unwrap();
        assert!(credits.review.is_some());

        let response = call(&mut daemon, json!({"id": ""}));
        assert_eq!(
            response.error.map(|error| error.code),
            Some(error_codes::INVALID_REQUEST.to_owned())
        );
        let response = call(&mut daemon, json!({"id": "9999"}));
        assert_eq!(
            response.error.map(|error| error.code),
            Some(error_codes::NOT_FOUND.to_owned())
        );
    }
}
