use talune_protocol::payloads::{CollectionFeedParams, CollectionFeedResult};
use talune_protocol::{capabilities, image_limits, item_types, methods, Message};

const REQUEST: &str = include_str!("../fixtures/requests/collection.feed.json");
const RESPONSE: &str = include_str!("../fixtures/responses/collection.feed.json");

#[test]
fn feed_fixture_carries_release_and_mix_entries() {
    let Message::Request(request) = Message::parse(REQUEST).unwrap() else {
        panic!("request esperado");
    };
    assert_eq!(request.method, methods::COLLECTION_FEED);
    let params: CollectionFeedParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.limit(), 20);

    let Message::Response(response) = Message::parse(RESPONSE).unwrap() else {
        panic!("response esperado");
    };
    let feed: CollectionFeedResult = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(feed.unseen_total, 1);
    assert_eq!(feed.entries.len(), 2);
    assert!(feed.images.is_some());

    let release = &feed.entries[0];
    assert_eq!(release.occurred_at, "2026-11-01");
    assert!(!release.seen);
    assert_eq!(release.item.item_type, item_types::ALBUM);
    assert_eq!(release.item.subtype.as_deref(), Some("single"));

    let mix = &feed.entries[1];
    assert!(mix.seen);
    assert_eq!(mix.occurred_at, "2026-10-01");
    assert_eq!(mix.item.item_type, item_types::PLAYLIST);
    assert_eq!(mix.item.subtype.as_deref(), Some("mix"));
    assert!(image_limits::is_ticket(
        mix.item.image_id.as_deref().unwrap()
    ));
}

#[test]
fn feed_params_validate_the_limit() {
    assert!(CollectionFeedParams::default().is_valid());
    assert!(CollectionFeedParams { limit: Some(1) }.is_valid());
    assert!(CollectionFeedParams { limit: Some(100) }.is_valid());
    for limit in [0, 101] {
        let params = CollectionFeedParams { limit: Some(limit) };
        assert!(!params.is_valid(), "limite {limit}");
    }
}

#[test]
fn feed_capability_and_method_are_announced() {
    assert!(capabilities::ALL.contains(&capabilities::COLLECTION_FEED));
    assert!(methods::ALL.contains(&methods::COLLECTION_FEED));
}

#[test]
fn feed_fixture_carries_no_secrets() {
    for fixture in [REQUEST, RESPONSE] {
        let lowered = fixture.to_lowercase();
        for forbidden in ["token=", "signature", "x-amz", "bearer", "jwt", "expires="] {
            assert!(!lowered.contains(forbidden), "fixture contém {forbidden}");
        }
    }
}

#[cfg(feature = "fake")]
mod fake {
    use super::*;
    use serde_json::json;
    use talune_protocol::fake::FakeDaemon;
    use talune_protocol::{error_codes, Request, Response};

    fn call(daemon: &mut FakeDaemon, params: serde_json::Value) -> Response {
        let messages = daemon.handle(Message::Request(Request::new(
            1,
            methods::COLLECTION_FEED,
            params,
        )));
        let Message::Response(response) = messages.into_iter().next().unwrap() else {
            panic!("response esperado");
        };
        response
    }

    fn login(daemon: &mut FakeDaemon) {
        daemon.handle(Message::Request(Request::new(
            1,
            methods::AUTH_LOGIN,
            json!({}),
        )));
        daemon.complete_login();
    }

    #[test]
    fn feed_requires_session_and_trims_to_the_limit() {
        let mut daemon = FakeDaemon::new();
        let response = call(&mut daemon, json!({}));
        assert_eq!(
            response.error.map(|error| error.code),
            Some(error_codes::UNAUTHORIZED.to_owned())
        );

        login(&mut daemon);
        let response = call(&mut daemon, json!({"limit": 1}));
        let feed: CollectionFeedResult = serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(feed.entries.len(), 1);
        assert_eq!(feed.unseen_total, 2);

        let response = call(&mut daemon, json!(null));
        let feed: CollectionFeedResult = serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(feed.entries.len(), 3);
    }

    #[test]
    fn feed_rejects_invalid_limit() {
        let mut daemon = FakeDaemon::new();
        login(&mut daemon);
        for params in [json!({"limit": 0}), json!({"limit": 101})] {
            let response = call(&mut daemon, params);
            assert_eq!(
                response.error.map(|error| error.code),
                Some(error_codes::INVALID_REQUEST.to_owned())
            );
        }
    }
}
