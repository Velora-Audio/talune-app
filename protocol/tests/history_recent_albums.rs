use serde_json::json;
use talune_protocol::payloads::{
    HistoryEntry, LibraryHistoryParams, LibraryHistoryResult, LibraryRecentAlbumsParams,
    LibraryRecentAlbumsResult, RecentAlbumEntry,
};
use talune_protocol::{
    capabilities, error_codes, events, item_types, methods, Message, PROTOCOL_MINOR,
};

const HISTORY_REQUEST: &str = include_str!("../fixtures/requests/library.history.json");
const HISTORY_CURSOR_REQUEST: &str =
    include_str!("../fixtures/requests/library.history.cursor.json");
const HISTORY_RESPONSE: &str = include_str!("../fixtures/responses/library.history.json");
const HISTORY_INVALID: &str = include_str!("../fixtures/responses/library.history.invalid.json");
const ALBUMS_REQUEST: &str = include_str!("../fixtures/requests/library.recentAlbums.json");
const ALBUMS_RESPONSE: &str = include_str!("../fixtures/responses/library.recentAlbums.json");
const HISTORY_CHANGED: &str = include_str!("../fixtures/events/library.historyChanged.json");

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
fn wire_is_1_24_and_announces_the_new_methods_and_event() {
    assert_eq!(PROTOCOL_MINOR, 25);
    assert!(methods::ALL.contains(&methods::LIBRARY_HISTORY));
    assert!(methods::ALL.contains(&methods::LIBRARY_RECENT_ALBUMS));
    assert!(events::ALL.contains(&events::LIBRARY_HISTORY_CHANGED));
    assert_eq!(methods::LIBRARY_HISTORY, "library.history");
    assert_eq!(methods::LIBRARY_RECENT_ALBUMS, "library.recentAlbums");
    assert_eq!(events::LIBRARY_HISTORY_CHANGED, "library.historyChanged");
    assert!(capabilities::ALL.contains(&capabilities::LIBRARY));
}

#[test]
fn history_fixtures_are_typed() {
    let request: LibraryHistoryParams = params(HISTORY_REQUEST);
    assert_eq!(request.limit(), 50);
    assert_eq!(request.cursor, None);
    assert!(request.is_valid());

    let cursor: LibraryHistoryParams = params(HISTORY_CURSOR_REQUEST);
    assert_eq!(cursor.limit(), 1);
    assert_eq!(cursor.cursor.as_deref(), Some("1759990000000:41"));
    assert!(cursor.is_valid());

    let page: LibraryHistoryResult = result(HISTORY_RESPONSE);
    assert_eq!(page.items.len(), 2);
    let first = &page.items[0];
    assert_eq!(first.play_id, 42);
    assert_eq!(first.track_id, 3001);
    assert_eq!(first.title.as_deref(), Some("Faixa Um"));
    assert_eq!(first.album_id.as_deref(), Some("2001"));
    assert_eq!(first.image_id.as_deref(), Some("alb/2001"));
    assert_eq!(first.duration_ms, Some(215_000));
    assert_eq!(first.played_at, 1_760_000_000_000);
    assert!(page.items[0].played_at > page.items[1].played_at);
    assert_eq!(page.items[1].album_id, None);
    assert_eq!(page.next_cursor.as_deref(), Some("1759990000000:41"));

    let Message::Response(invalid) = Message::parse(HISTORY_INVALID).unwrap() else {
        panic!("response esperado");
    };
    assert!(invalid.is_valid());
    assert_eq!(
        invalid.error.map(|error| error.code),
        Some(error_codes::INVALID_REQUEST.to_string())
    );
}

#[test]
fn history_params_default_and_validate() {
    let params = LibraryHistoryParams::default();
    assert_eq!(params.limit(), 50);
    assert!(params.is_valid());

    for params in [
        LibraryHistoryParams {
            limit: Some(0),
            cursor: None,
        },
        LibraryHistoryParams {
            limit: Some(101),
            cursor: None,
        },
        LibraryHistoryParams {
            limit: None,
            cursor: Some(String::new()),
        },
        LibraryHistoryParams {
            limit: None,
            cursor: Some("x".repeat(talune_protocol::catalog_limits::MAX_CURSOR_LEN + 1)),
        },
    ] {
        assert!(!params.is_valid(), "{params:?}");
    }
}

#[test]
fn history_entry_optional_fields_are_omitted() {
    let entry: HistoryEntry = serde_json::from_value(json!({
        "play_id": 1,
        "track_id": 7,
        "played_at": 1
    }))
    .unwrap();
    assert_eq!(entry.title, None);
    let encoded = serde_json::to_value(&entry).unwrap();
    assert_eq!(
        encoded,
        json!({"play_id": 1, "track_id": 7, "played_at": 1})
    );

    let page: LibraryHistoryResult = serde_json::from_value(json!({"items": []})).unwrap();
    assert!(page.items.is_empty());
    assert_eq!(page.next_cursor, None);
    assert_eq!(serde_json::to_value(&page).unwrap(), json!({"items": []}));
}

#[test]
fn recent_albums_fixtures_are_typed() {
    let request: LibraryRecentAlbumsParams = params(ALBUMS_REQUEST);
    assert_eq!(request.limit(), 50);
    assert_eq!(request.offset(), 0);
    assert!(request.is_valid());

    let page: LibraryRecentAlbumsResult = result(ALBUMS_RESPONSE);
    assert_eq!(page.total, 2);
    let tracks_only = &page.items[0];
    assert!(!tracks_only.album_saved);
    assert_eq!(tracks_only.album.item_type, item_types::ALBUM);
    assert_eq!(tracks_only.album.image_id.as_deref(), Some("alb/2002"));
    assert_eq!(tracks_only.tracks.len(), 1);
    assert_eq!(tracks_only.tracks[0].item_type, item_types::TRACK);
    assert_eq!(tracks_only.tracks[0].track_number, Some(5));
    assert_eq!(tracks_only.tracks[0].album_id.as_deref(), Some("2002"));

    let saved = &page.items[1];
    assert!(saved.album_saved);
    assert!(saved.tracks.is_empty());
    assert_eq!(saved.album.saved, Some(true));
    assert!(tracks_only.added_at > saved.added_at);
}

#[test]
fn recent_albums_params_default_and_validate() {
    let params = LibraryRecentAlbumsParams::default();
    assert_eq!(params.limit(), 50);
    assert_eq!(params.offset(), 0);
    assert!(params.is_valid());
    for limit in [0, 101] {
        let params = LibraryRecentAlbumsParams {
            limit: Some(limit),
            offset: None,
        };
        assert!(!params.is_valid(), "{limit}");
    }
}

#[test]
fn saved_album_entry_omits_tracks() {
    let entry = RecentAlbumEntry {
        album: talune_protocol::payloads::CatalogItem::new(item_types::ALBUM, "1", "Álbum"),
        album_saved: true,
        added_at: 5,
        tracks: Vec::new(),
    };
    let encoded = serde_json::to_value(&entry).unwrap();
    assert!(encoded.get("tracks").is_none());
    assert_eq!(encoded["album_saved"], true);
    assert_eq!(encoded["added_at"], 5);
}

#[test]
fn history_changed_event_is_empty() {
    let Message::Event(event) = Message::parse(HISTORY_CHANGED).unwrap() else {
        panic!("event esperado");
    };
    assert_eq!(event.method, events::LIBRARY_HISTORY_CHANGED);
    assert!(event.seq.is_some());
    assert_eq!(event.params, json!({}));
}

#[test]
fn fixtures_carry_no_secrets_or_urls() {
    for fixture in [
        HISTORY_REQUEST,
        HISTORY_CURSOR_REQUEST,
        HISTORY_RESPONSE,
        HISTORY_INVALID,
        ALBUMS_REQUEST,
        ALBUMS_RESPONSE,
        HISTORY_CHANGED,
    ] {
        let lowered = fixture.to_lowercase();
        for forbidden in ["token", "signature", "x-amz", "bearer", "://", "jwt"] {
            assert!(!lowered.contains(forbidden), "fixture contém {forbidden}");
        }
    }
}

#[cfg(feature = "fake")]
mod fake {
    use super::*;
    use talune_protocol::fake::FakeDaemon;
    use talune_protocol::{Request, Response};

    fn call(daemon: &mut FakeDaemon, method: &str, params: serde_json::Value) -> Vec<Message> {
        daemon.handle(Message::Request(Request::new(1, method, params)))
    }

    fn first_response(messages: &[Message]) -> &Response {
        let Message::Response(response) = &messages[0] else {
            panic!("response esperado");
        };
        response
    }

    fn error_code(messages: &[Message]) -> Option<&str> {
        first_response(messages)
            .error
            .as_ref()
            .map(|error| error.code.as_str())
    }

    #[test]
    fn history_pages_with_the_cursor_until_the_end() {
        let mut daemon = FakeDaemon::new();
        let messages = call(&mut daemon, methods::LIBRARY_HISTORY, json!({"limit": 1}));
        let first: LibraryHistoryResult =
            serde_json::from_value(first_response(&messages).result.clone().unwrap()).unwrap();
        assert_eq!(first.items.len(), 1);
        let cursor = first.next_cursor.clone().expect("next_cursor");

        let messages = call(
            &mut daemon,
            methods::LIBRARY_HISTORY,
            json!({"limit": 1, "cursor": cursor}),
        );
        let second: LibraryHistoryResult =
            serde_json::from_value(first_response(&messages).result.clone().unwrap()).unwrap();
        assert_eq!(second.items.len(), 1);
        assert_ne!(second.items[0].play_id, first.items[0].play_id);
        assert!(second.items[0].played_at <= first.items[0].played_at);
        assert_eq!(second.next_cursor, None);
    }

    #[test]
    fn history_rejects_invalid_limit_and_cursor() {
        let mut daemon = FakeDaemon::new();
        for params in [
            json!({"limit": 0}),
            json!({"limit": 101}),
            json!({"cursor": ""}),
            json!({"cursor": "desconhecido"}),
        ] {
            let messages = call(&mut daemon, methods::LIBRARY_HISTORY, params.clone());
            assert_eq!(
                error_code(&messages),
                Some(error_codes::INVALID_REQUEST),
                "{params}"
            );
        }
    }

    #[test]
    fn recent_albums_serve_one_list_and_validate_limits() {
        let mut daemon = FakeDaemon::new();
        let messages = call(&mut daemon, methods::LIBRARY_RECENT_ALBUMS, json!({}));
        let page: LibraryRecentAlbumsResult =
            serde_json::from_value(first_response(&messages).result.clone().unwrap()).unwrap();
        assert_eq!(page.total, 2);
        assert!(!page.items[0].album_saved);
        assert!(page.items[1].album_saved);

        let messages = call(
            &mut daemon,
            methods::LIBRARY_RECENT_ALBUMS,
            json!({"offset": 1}),
        );
        let page: LibraryRecentAlbumsResult =
            serde_json::from_value(first_response(&messages).result.clone().unwrap()).unwrap();
        assert_eq!(page.total, 2);
        assert_eq!(page.items.len(), 1);
        assert!(page.items[0].album_saved);

        for params in [json!({"limit": 0}), json!({"limit": 101})] {
            let messages = call(&mut daemon, methods::LIBRARY_RECENT_ALBUMS, params.clone());
            assert_eq!(
                error_code(&messages),
                Some(error_codes::INVALID_REQUEST),
                "{params}"
            );
        }
    }
}
