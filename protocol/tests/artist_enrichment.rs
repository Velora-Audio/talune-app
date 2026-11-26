use serde_json::json;
use talune_protocol::payloads::{CatalogItem, CatalogPage, LibrarySaveParams, LibrarySaveResult};
use talune_protocol::{
    capabilities, item_types, library_save_kinds, methods, section_kinds, Message,
};

const SAVE_REQUEST: &str = include_str!("../fixtures/requests/library.save.json");
const SAVE_RESPONSE: &str = include_str!("../fixtures/responses/library.save.json");
const REMOVE_REQUEST: &str = include_str!("../fixtures/requests/library.remove.json");
const REMOVE_RESPONSE: &str = include_str!("../fixtures/responses/library.remove.json");
const ARTIST: &str = include_str!("../fixtures/responses/catalog.artist.enriched.json");

fn request_params<T: serde::de::DeserializeOwned>(fixture: &str) -> T {
    let Message::Request(request) = Message::parse(fixture).unwrap() else {
        panic!("request esperado");
    };
    serde_json::from_value(request.params).unwrap()
}

fn response_result<T: serde::de::DeserializeOwned>(fixture: &str) -> T {
    let Message::Response(response) = Message::parse(fixture).unwrap() else {
        panic!("response esperado");
    };
    serde_json::from_value(response.result.unwrap()).unwrap()
}

#[test]
fn save_kinds_are_singular_and_extensible() {
    assert_eq!(item_types::VIDEO, "video");
    assert_eq!(
        library_save_kinds::ALL,
        &["artist", "album", "playlist", "track", "video"]
    );
    assert!(library_save_kinds::is_known("video"));
    assert!(!library_save_kinds::is_known("videos"));
    assert!(capabilities::ALL.contains(&capabilities::LIBRARY_WRITE));
    assert!(methods::ALL.contains(&methods::LIBRARY_SAVE));
    assert!(methods::ALL.contains(&methods::LIBRARY_REMOVE));
}

#[test]
fn save_and_remove_fixtures_are_typed() {
    let save: LibrarySaveParams = request_params(SAVE_REQUEST);
    assert_eq!(save.kind, "artist");
    assert!(save.is_known_kind());
    let result: LibrarySaveResult = response_result(SAVE_RESPONSE);
    assert!(result.saved);

    let remove: LibrarySaveParams = request_params(REMOVE_REQUEST);
    assert_eq!(remove.id, "1001");
    let result: LibrarySaveResult = response_result(REMOVE_RESPONSE);
    assert!(!result.saved);
}

#[test]
fn enriched_artist_page_carries_new_sections_and_saved() {
    let page: CatalogPage = response_result(ARTIST);
    let item = page.item.as_ref().expect("item");
    assert_eq!(item.saved, Some(true));
    assert!(page.section(section_kinds::LATEST_RELEASE).is_some());
    assert!(page.section(section_kinds::SIMILAR_ARTISTS).is_some());
    assert!(page.section(section_kinds::VIDEOS).is_some());
    assert_eq!(
        page.section(section_kinds::VIDEOS).unwrap().items[0].item_type,
        item_types::VIDEO
    );
}

#[test]
fn saved_is_optional_and_absent_by_default() {
    let item: CatalogItem =
        serde_json::from_value(json!({"type": "artist", "id": "1", "title": "x"})).unwrap();
    assert_eq!(item.saved, None);
    let encoded = serde_json::to_value(&item).unwrap();
    assert!(encoded.get("saved").is_none());
}

#[test]
fn fixtures_carry_no_secrets() {
    for fixture in [
        SAVE_REQUEST,
        SAVE_RESPONSE,
        REMOVE_REQUEST,
        REMOVE_RESPONSE,
        ARTIST,
    ] {
        let lowered = fixture.to_lowercase();
        for forbidden in ["token=", "signature", "x-amz", "bearer", "http://"] {
            assert!(!lowered.contains(forbidden), "fixture contém {forbidden}");
        }
    }
}

#[cfg(feature = "fake")]
mod fake {
    use super::*;
    use talune_protocol::fake::FakeDaemon;
    use talune_protocol::{error_codes, Request, Response};

    fn call(daemon: &mut FakeDaemon, method: &str, params: serde_json::Value) -> Response {
        let messages = daemon.handle(Message::Request(Request::new(1, method, params)));
        let Message::Response(response) = messages.into_iter().next().unwrap() else {
            panic!("response esperado");
        };
        response
    }

    fn login(daemon: &mut FakeDaemon) {
        call(daemon, methods::AUTH_LOGIN, json!({}));
        daemon.complete_login();
    }

    #[test]
    fn save_requires_session_and_updates_the_artist_item() {
        let mut daemon = FakeDaemon::new();
        let response = call(
            &mut daemon,
            methods::LIBRARY_SAVE,
            json!({"kind": "artist", "id": "1001"}),
        );
        assert_eq!(
            response.error.map(|error| error.code),
            Some(error_codes::UNAUTHORIZED.to_owned())
        );

        login(&mut daemon);
        let response = call(
            &mut daemon,
            methods::LIBRARY_SAVE,
            json!({"kind": "artist", "id": "1001"}),
        );
        assert_eq!(response.result.unwrap()["saved"], true);

        let response = call(&mut daemon, methods::CATALOG_ARTIST, json!({"id": "1001"}));
        let result = response.result.unwrap();
        assert_eq!(result["item"]["saved"], true);

        let response = call(
            &mut daemon,
            methods::LIBRARY_REMOVE,
            json!({"kind": "artist", "id": "1001"}),
        );
        assert_eq!(response.result.unwrap()["saved"], false);
    }

    #[test]
    fn save_rejects_unknown_kind_or_empty_id() {
        let mut daemon = FakeDaemon::new();
        login(&mut daemon);
        for params in [
            json!({"kind": "artist", "id": ""}),
            json!({"kind": "future", "id": "1001"}),
        ] {
            let response = call(&mut daemon, methods::LIBRARY_SAVE, params);
            assert_eq!(
                response.error.map(|error| error.code),
                Some(error_codes::INVALID_REQUEST.to_owned())
            );
        }
    }
}
