use serde_json::json;
use talune_protocol::payloads::{
    LibraryRecentsParams, LibraryRecentsRemoveParams, LibraryRecentsRemoveResult,
    LibraryRecentsResult,
};
use talune_protocol::{events, methods, Message};

const REQUEST: &str = include_str!("../fixtures/requests/library.recents.json");
const RESPONSE: &str = include_str!("../fixtures/responses/library.recents.json");
const REMOVE_REQUEST: &str = include_str!("../fixtures/requests/library.recentsRemove.json");
const REMOVE_RESPONSE: &str = include_str!("../fixtures/responses/library.recentsRemove.json");
const CHANGED: &str = include_str!("../fixtures/events/library.recentsChanged.json");

#[test]
fn recents_fixtures_are_typed() {
    let Message::Request(request) = Message::parse(REQUEST).unwrap() else {
        panic!("request esperado");
    };
    assert_eq!(request.method, methods::LIBRARY_RECENTS);
    let params: LibraryRecentsParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.day_limit(), 7);
    assert_eq!(params.entry_limit(), 50);
    assert!(params.is_valid());

    let Message::Response(response) = Message::parse(RESPONSE).unwrap() else {
        panic!("response esperado");
    };
    let result: LibraryRecentsResult = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(result.days.len(), 2);
    let entry = &result.days[0].entries[0];
    assert_eq!(entry.kind, "album");
    assert_eq!(entry.play_count, 8);
    assert_eq!(entry.image_id.as_deref(), Some("alb/2001"));
    assert_eq!(entry.subtitle.as_deref(), Some("Álbum"));
    assert_eq!(entry.owner.as_deref(), Some("Artista Alfa"));
    assert_eq!(result.days[1].entries[0].kind, "playlist");
}

#[test]
fn remove_and_changed_are_typed() {
    let Message::Request(request) = Message::parse(REMOVE_REQUEST).unwrap() else {
        panic!("request esperado");
    };
    assert_eq!(request.method, methods::LIBRARY_RECENTS_REMOVE);
    let params: LibraryRecentsRemoveParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.kind, "album");
    assert_eq!(params.item_id, "2001");

    let Message::Response(response) = Message::parse(REMOVE_RESPONSE).unwrap() else {
        panic!("response esperado");
    };
    let result: LibraryRecentsRemoveResult =
        serde_json::from_value(response.result.unwrap()).unwrap();
    assert!(result.removed);

    let Message::Event(event) = Message::parse(CHANGED).unwrap() else {
        panic!("event esperado");
    };
    assert_eq!(event.method, events::LIBRARY_RECENTS_CHANGED);
    assert!(event.seq.is_some());
    assert_eq!(event.params, json!({}));
}

#[test]
fn defaults_apply_when_params_are_absent() {
    let params = LibraryRecentsParams::default();
    assert_eq!(params.day_limit(), 7);
    assert_eq!(params.entry_limit(), 50);
    assert!(params.is_valid());

    for params in [
        LibraryRecentsParams {
            day_limit: Some(0),
            entry_limit: None,
        },
        LibraryRecentsParams {
            day_limit: None,
            entry_limit: Some(101),
        },
    ] {
        assert!(!params.is_valid());
    }
}

#[test]
fn entry_fields_are_optional_and_absent_by_default() {
    let entry: talune_protocol::payloads::RecentsEntry = serde_json::from_value(json!({
        "kind": "artist",
        "title": "Artista",
        "play_count": 1,
        "last_played_at": 1
    }))
    .unwrap();
    assert_eq!(entry.subtitle, None);
    assert_eq!(entry.image_id, None);
    let encoded = serde_json::to_value(&entry).unwrap();
    assert!(encoded.get("image_id").is_none());
    assert!(encoded.get("tracks").is_none());
}

#[test]
fn recents_carry_no_secrets() {
    for fixture in [REQUEST, RESPONSE, REMOVE_REQUEST, REMOVE_RESPONSE, CHANGED] {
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

    fn call(daemon: &mut FakeDaemon, method: &str, params: serde_json::Value) -> Vec<Message> {
        daemon.handle(Message::Request(Request::new(1, method, params)))
    }

    fn first_response(messages: &[Message]) -> &Response {
        let Message::Response(response) = &messages[0] else {
            panic!("response esperado");
        };
        response
    }

    #[test]
    fn serves_days_and_validates_limits() {
        let mut daemon = FakeDaemon::new();
        let messages = call(&mut daemon, methods::LIBRARY_RECENTS, json!({}));
        let result: LibraryRecentsResult =
            serde_json::from_value(first_response(&messages).result.clone().unwrap()).unwrap();
        assert_eq!(result.days[0].entries[0].kind, "album");

        for params in [
            json!({"day_limit": 0}),
            json!({"day_limit": 101}),
            json!({"entry_limit": 0}),
            json!({"entry_limit": 101}),
        ] {
            let messages = call(&mut daemon, methods::LIBRARY_RECENTS, params);
            assert_eq!(
                first_response(&messages)
                    .error
                    .as_ref()
                    .map(|error| error.code.as_str()),
                Some(error_codes::INVALID_REQUEST)
            );
        }
    }

    #[test]
    fn remove_hides_the_entry_and_emits_changed() {
        let mut daemon = FakeDaemon::new();
        let messages = call(
            &mut daemon,
            methods::LIBRARY_RECENTS_REMOVE,
            json!({"kind": "album", "item_id": "2001"}),
        );
        let result: LibraryRecentsRemoveResult =
            serde_json::from_value(first_response(&messages).result.clone().unwrap()).unwrap();
        assert!(result.removed);
        let Message::Event(event) = messages.last().unwrap() else {
            panic!("event esperado");
        };
        assert_eq!(event.method, events::LIBRARY_RECENTS_CHANGED);

        let messages = call(&mut daemon, methods::LIBRARY_RECENTS, json!({}));
        let result: LibraryRecentsResult =
            serde_json::from_value(first_response(&messages).result.clone().unwrap()).unwrap();
        assert_eq!(result.days.len(), 1);
        assert_eq!(result.days[0].date, "2026-11-08");

        let messages = call(
            &mut daemon,
            methods::LIBRARY_RECENTS_REMOVE,
            json!({"kind": "album", "item_id": "2001"}),
        );
        let result: LibraryRecentsRemoveResult =
            serde_json::from_value(first_response(&messages).result.clone().unwrap()).unwrap();
        assert!(!result.removed);
    }

    #[test]
    fn remove_rejects_empty_kind_or_item_id() {
        let mut daemon = FakeDaemon::new();
        for params in [
            json!({"kind": "", "item_id": "2001"}),
            json!({"kind": "album", "item_id": ""}),
        ] {
            let messages = call(&mut daemon, methods::LIBRARY_RECENTS_REMOVE, params);
            assert_eq!(
                first_response(&messages)
                    .error
                    .as_ref()
                    .map(|error| error.code.as_str()),
                Some(error_codes::INVALID_REQUEST)
            );
        }
    }
}
