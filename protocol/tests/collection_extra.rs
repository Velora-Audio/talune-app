use serde_json::json;
use talune_protocol::payloads::{
    CollectionPurchasesResult, LibraryQueryParams, LibrarySaveParams, LibrarySaveResult,
    SaveLaterListParams, SaveLaterPage,
};
use talune_protocol::{capabilities, item_types, library_kinds, methods, Message};

const SAVE_LATER_REQUEST: &str = include_str!("../fixtures/requests/collection.saveLater.json");
const SAVE_LATER_RESPONSE: &str = include_str!("../fixtures/responses/collection.saveLater.json");
const ADD_REQUEST: &str = include_str!("../fixtures/requests/collection.saveLaterAdd.json");
const ADD_RESPONSE: &str = include_str!("../fixtures/responses/collection.saveLaterAdd.json");
const REMOVE_REQUEST: &str = include_str!("../fixtures/requests/collection.saveLaterRemove.json");
const REMOVE_RESPONSE: &str = include_str!("../fixtures/responses/collection.saveLaterRemove.json");
const PURCHASES_REQUEST: &str = include_str!("../fixtures/requests/collection.purchases.json");
const PURCHASES_RESPONSE: &str = include_str!("../fixtures/responses/collection.purchases.json");

fn params<T: serde::de::DeserializeOwned>(fixture: &str) -> T {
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
fn collection_kinds_and_capability_are_announced() {
    assert!(capabilities::ALL.contains(&capabilities::COLLECTION_EXTRAS));
    for method in [
        methods::COLLECTION_SAVE_LATER,
        methods::COLLECTION_SAVE_LATER_ADD,
        methods::COLLECTION_SAVE_LATER_REMOVE,
        methods::COLLECTION_PURCHASES,
    ] {
        assert!(methods::ALL.contains(&method));
    }
    assert_eq!(
        library_kinds::item_type("mixes"),
        Some(item_types::PLAYLIST)
    );
    assert_eq!(library_kinds::item_type("videos"), Some(item_types::VIDEO));
    assert_eq!(
        library_kinds::ALL,
        &[
            "albums",
            "artists",
            "tracks",
            "playlists",
            "favorites",
            "mixes",
            "videos"
        ]
    );
}

#[test]
fn collection_fixtures_are_typed() {
    let list: SaveLaterListParams = params(SAVE_LATER_REQUEST);
    assert_eq!(list.limit(), 20);
    let page: SaveLaterPage = result(SAVE_LATER_RESPONSE);
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.next_cursor.as_deref(), Some("cur-save-later-2"));

    let add: LibrarySaveParams = params(ADD_REQUEST);
    assert_eq!(add.kind, "album");
    let saved: LibrarySaveResult = result(ADD_RESPONSE);
    assert!(saved.saved);

    let remove: LibrarySaveParams = params(REMOVE_REQUEST);
    assert_eq!(remove.id, "2001");
    let saved: LibrarySaveResult = result(REMOVE_RESPONSE);
    assert!(!saved.saved);

    let _: serde_json::Value = params(PURCHASES_REQUEST);
    let purchases: CollectionPurchasesResult = result(PURCHASES_RESPONSE);
    assert_eq!(purchases.albums.len(), 1);
    assert_eq!(purchases.tracks.len(), 1);
    assert_eq!(purchases.unreadable, 1);
}

#[test]
fn downloaded_filter_is_optional_and_absent_by_default() {
    let params: LibraryQueryParams = serde_json::from_value(json!({"kind": "tracks"})).unwrap();
    assert_eq!(params.downloaded, None);
    let encoded = serde_json::to_value(&params).unwrap();
    assert!(encoded.get("downloaded").is_none());

    let params: LibraryQueryParams =
        serde_json::from_value(json!({"kind": "tracks", "downloaded": true})).unwrap();
    assert_eq!(params.downloaded, Some(true));
}

#[test]
fn collection_fixtures_carry_no_secrets() {
    for fixture in [
        SAVE_LATER_REQUEST,
        SAVE_LATER_RESPONSE,
        ADD_REQUEST,
        ADD_RESPONSE,
        REMOVE_REQUEST,
        REMOVE_RESPONSE,
        PURCHASES_REQUEST,
        PURCHASES_RESPONSE,
    ] {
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
    use talune_protocol::{error_codes, Request, Response};

    fn call(daemon: &mut FakeDaemon, method: &str, params: serde_json::Value) -> Response {
        let messages = daemon.handle(Message::Request(Request::new(1, method, params)));
        let Message::Response(response) = messages.into_iter().next().unwrap() else {
            panic!("response esperado");
        };
        response
    }

    #[test]
    fn save_later_pages_and_add_requires_session() {
        let mut daemon = FakeDaemon::new();
        let response = call(&mut daemon, methods::COLLECTION_SAVE_LATER, json!({}));
        let page: SaveLaterPage = serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(page.next_cursor.as_deref(), Some("cur-save-later-2"));

        let response = call(
            &mut daemon,
            methods::COLLECTION_SAVE_LATER,
            json!({"cursor": "cur-save-later-2"}),
        );
        let page: SaveLaterPage = serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(page.next_cursor, None);

        let response = call(
            &mut daemon,
            methods::COLLECTION_SAVE_LATER_ADD,
            json!({"kind": "album", "id": "2001"}),
        );
        assert_eq!(
            response.error.map(|error| error.code),
            Some(error_codes::UNAUTHORIZED.to_owned())
        );
    }

    #[test]
    fn purchases_report_unreadable_without_failing() {
        let mut daemon = FakeDaemon::new();
        let response = call(&mut daemon, methods::COLLECTION_PURCHASES, json!({}));
        let result: CollectionPurchasesResult =
            serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(result.unreadable, 1);
    }

    #[test]
    fn library_query_accepts_mixes_and_videos() {
        let mut daemon = FakeDaemon::new();
        for kind in ["mixes", "videos"] {
            let response = call(&mut daemon, methods::LIBRARY_QUERY, json!({"kind": kind}));
            assert!(response.error.is_none(), "{kind}");
        }
    }
}
