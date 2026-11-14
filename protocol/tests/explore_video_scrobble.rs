use talune_protocol::payloads::{
    CatalogDetailParams, CatalogExploreParams, CatalogPage, ScrobbleChallenge,
    ScrobbleCompleteParams, ScrobbleStatus,
};
use talune_protocol::{capabilities, error_codes, item_types, methods, section_kinds, Message};

const EXPLORE_REQUEST: &str = include_str!("../fixtures/requests/catalog.explore.json");
const EXPLORE_RESPONSE: &str = include_str!("../fixtures/responses/catalog.explore.json");
const VIDEO_REQUEST: &str = include_str!("../fixtures/requests/catalog.video.json");
const VIDEO_RESPONSE: &str = include_str!("../fixtures/responses/catalog.video.json");
const VIDEO_NOT_FOUND: &str = include_str!("../fixtures/responses/catalog.video.not_found.json");
const STATUS_REQUEST: &str = include_str!("../fixtures/requests/scrobble.status.json");
const STATUS_RESPONSE: &str = include_str!("../fixtures/responses/scrobble.status.json");
const LOGIN_REQUEST: &str = include_str!("../fixtures/requests/scrobble.login.json");
const LOGIN_RESPONSE: &str = include_str!("../fixtures/responses/scrobble.login.json");
const COMPLETE_REQUEST: &str = include_str!("../fixtures/requests/scrobble.complete.json");
const COMPLETE_RESPONSE: &str = include_str!("../fixtures/responses/scrobble.complete.json");
const LOGOUT_REQUEST: &str = include_str!("../fixtures/requests/scrobble.logout.json");
const LOGOUT_RESPONSE: &str = include_str!("../fixtures/responses/scrobble.logout.json");

fn fixture_params<T: serde::de::DeserializeOwned>(fixture: &str) -> T {
    let Message::Request(request) = Message::parse(fixture).unwrap() else {
        panic!("request esperado");
    };
    serde_json::from_value(request.params).unwrap()
}

fn result<T: serde::de::DeserializeOwned>(fixture: &str) -> T {
    let Message::Response(response) = Message::parse(fixture).unwrap() else {
        panic!("response esperado");
    };
    serde_json::from_value(response.result.unwrap()).unwrap()
}

#[test]
fn explore_and_video_fixtures_are_typed() {
    let params: CatalogExploreParams = fixture_params(EXPLORE_REQUEST);
    assert_eq!(params.limit, Some(20));
    let page: CatalogPage = result(EXPLORE_RESPONSE);
    assert!(page
        .sections
        .iter()
        .any(|section| section.kind == section_kinds::NEW_RELEASES));
    assert!(page
        .sections
        .iter()
        .any(|section| section.kind == section_kinds::TOP_HITS));

    let params: CatalogDetailParams = fixture_params(VIDEO_REQUEST);
    assert_eq!(params.id, "4001");
    let page: CatalogPage = result(VIDEO_RESPONSE);
    assert_eq!(page.item.as_ref().unwrap().item_type, item_types::VIDEO);
    let similar = page.section(section_kinds::SIMILAR_VIDEOS).unwrap();
    assert_eq!(similar.items[0].item_type, item_types::VIDEO);

    let Message::Response(response) = Message::parse(VIDEO_NOT_FOUND).unwrap() else {
        panic!("response esperado");
    };
    assert_eq!(response.error.unwrap().code, error_codes::NOT_FOUND);
}

fn assert_desktop_auth_uri(uri: &str) {
    assert!(uri.starts_with("https://www.last.fm/api/auth/?"));
    assert!(uri.contains("api_key="));
    assert!(uri.contains("token="));
    let lowered = uri.to_lowercase();
    for forbidden in ["cb=", "sk=", "api_sig", "secret"] {
        assert!(
            !lowered.contains(forbidden),
            "verification_uri contém {forbidden}"
        );
    }
}

#[test]
fn scrobble_fixtures_carry_only_state_and_public_url() {
    let _: serde_json::Value = fixture_params(STATUS_REQUEST);
    let status: ScrobbleStatus = result(STATUS_RESPONSE);
    assert!(status.connected);
    assert_eq!(status.username.as_deref(), Some("ouvinte42"));
    assert_eq!(status.pending, Some(3));
    assert_eq!(status.enabled, Some(true));

    let _: serde_json::Value = fixture_params(LOGIN_REQUEST);
    let challenge: ScrobbleChallenge = result(LOGIN_RESPONSE);
    assert_eq!(challenge.expires_in, 300);
    assert_desktop_auth_uri(&challenge.verification_uri);

    let params: ScrobbleCompleteParams = fixture_params(COMPLETE_REQUEST);
    assert_eq!(params.login_id, challenge.login_id);
    let status: ScrobbleStatus = result(COMPLETE_RESPONSE);
    assert!(status.connected);

    let _: serde_json::Value = fixture_params(LOGOUT_REQUEST);
    let _: serde_json::Value = result(LOGOUT_RESPONSE);
}

#[test]
fn capabilities_and_methods_are_announced() {
    assert!(capabilities::ALL.contains(&capabilities::SCROBBLE));
    for method in [
        methods::CATALOG_EXPLORE,
        methods::CATALOG_VIDEO,
        methods::SCROBBLE_STATUS,
        methods::SCROBBLE_LOGIN,
        methods::SCROBBLE_COMPLETE,
        methods::SCROBBLE_LOGOUT,
    ] {
        assert!(methods::ALL.contains(&method));
    }
}

#[test]
fn scrobble_fixtures_carry_no_credentials() {
    for fixture in [
        STATUS_REQUEST,
        STATUS_RESPONSE,
        LOGIN_REQUEST,
        COMPLETE_REQUEST,
        COMPLETE_RESPONSE,
        LOGOUT_REQUEST,
        LOGOUT_RESPONSE,
    ] {
        let lowered = fixture.to_lowercase();
        for forbidden in [
            "apikey",
            "session_key",
            "token=",
            "sk=",
            "api_sig",
            "auth.gettoken",
            "secret",
            "signature",
            "bearer",
        ] {
            assert!(!lowered.contains(forbidden), "fixture contém {forbidden}");
        }
    }
    assert!(LOGIN_RESPONSE.contains("token="));
    let lowered = LOGIN_RESPONSE.to_lowercase();
    for forbidden in ["sk=", "api_sig", "secret", "signature", "bearer", "cb="] {
        assert!(!lowered.contains(forbidden), "login contém {forbidden}");
    }
}

#[cfg(feature = "fake")]
mod fake {
    use super::*;
    use serde_json::json;
    use talune_protocol::fake::FakeDaemon;
    use talune_protocol::{Request, Response};

    fn call(daemon: &mut FakeDaemon, method: &str, params: serde_json::Value) -> Response {
        let messages = daemon.handle(Message::Request(Request::new(1, method, params)));
        let Message::Response(response) = messages.into_iter().next().unwrap() else {
            panic!("response esperado");
        };
        response
    }

    #[test]
    fn explore_and_video_pages_are_served() {
        let mut daemon = FakeDaemon::new();
        let response = call(&mut daemon, methods::CATALOG_EXPLORE, json!({}));
        let page: CatalogPage = serde_json::from_value(response.result.unwrap()).unwrap();
        assert!(page.section("explore.new").is_some());

        let response = call(&mut daemon, methods::CATALOG_VIDEO, json!({"id": "4001"}));
        let page: CatalogPage = serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(page.item.unwrap().item_type, item_types::VIDEO);

        let response = call(&mut daemon, methods::CATALOG_VIDEO, json!({"id": "9999"}));
        assert_eq!(
            response.error.map(|error| error.code),
            Some(error_codes::NOT_FOUND.to_owned())
        );
    }

    #[test]
    fn scrobble_login_complete_and_logout() {
        let mut daemon = FakeDaemon::new();
        let response = call(&mut daemon, methods::SCROBBLE_STATUS, json!({}));
        let status: ScrobbleStatus = serde_json::from_value(response.result.unwrap()).unwrap();
        assert!(!status.connected);
        assert_eq!(status.username, None);

        let response = call(&mut daemon, methods::SCROBBLE_LOGIN, json!({}));
        let challenge: ScrobbleChallenge =
            serde_json::from_value(response.result.unwrap()).unwrap();
        assert_desktop_auth_uri(&challenge.verification_uri);

        let response = call(
            &mut daemon,
            methods::SCROBBLE_COMPLETE,
            json!({"login_id": challenge.login_id}),
        );
        let status: ScrobbleStatus = serde_json::from_value(response.result.unwrap()).unwrap();
        assert!(status.connected);

        let response = call(
            &mut daemon,
            methods::SCROBBLE_COMPLETE,
            json!({"login_id": "x"}),
        );
        assert_eq!(
            response.error.map(|error| error.code),
            Some(error_codes::INVALID_REQUEST.to_owned())
        );

        call(&mut daemon, methods::SCROBBLE_LOGOUT, json!({}));
        let response = call(&mut daemon, methods::SCROBBLE_STATUS, json!({}));
        let status: ScrobbleStatus = serde_json::from_value(response.result.unwrap()).unwrap();
        assert!(!status.connected);
    }
}
