use talune_protocol::image_limits;
use talune_protocol::payloads::{CatalogPage, SaveLaterListParams};
use talune_protocol::{capabilities, item_types, methods, section_kinds, Message};

const REQUEST: &str = include_str!("../fixtures/requests/collection.mixes.json");
const RESPONSE: &str = include_str!("../fixtures/responses/collection.mixes.json");

#[test]
fn mixes_fixture_is_a_mix_list_page() {
    let Message::Request(request) = Message::parse(REQUEST).unwrap() else {
        panic!("request esperado");
    };
    assert_eq!(request.method, methods::COLLECTION_MIXES);
    let params: SaveLaterListParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.limit(), 20);

    let Message::Response(response) = Message::parse(RESPONSE).unwrap() else {
        panic!("response esperado");
    };
    let page: CatalogPage = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(page.sections.len(), 1);
    let section = &page.sections[0];
    assert_eq!(section.kind, section_kinds::MIX_LIST);
    assert_eq!(section.items.len(), 1);
    assert_eq!(section.items[0].item_type, item_types::PLAYLIST);
    assert_eq!(section.items[0].subtype.as_deref(), Some("mix"));
    assert!(image_limits::is_ticket(
        section.items[0].image_id.as_deref().unwrap()
    ));
    assert_eq!(section.next_cursor.as_deref(), Some("cur-mixes-2"));
    assert_eq!(page.audience.as_deref(), Some("user"));
}

#[test]
fn mixes_capability_and_method_are_announced() {
    assert!(capabilities::ALL.contains(&capabilities::COLLECTION_MIXES));
    assert!(methods::ALL.contains(&methods::COLLECTION_MIXES));
    assert_eq!(section_kinds::MIX_LIST, "mix_list");
}

#[test]
fn mixes_fixture_carries_no_secrets() {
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
            methods::COLLECTION_MIXES,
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
    fn mixes_require_session_and_paginate() {
        let mut daemon = FakeDaemon::new();
        let response = call(&mut daemon, json!({}));
        assert_eq!(
            response.error.map(|error| error.code),
            Some(error_codes::UNAUTHORIZED.to_owned())
        );

        login(&mut daemon);
        let response = call(&mut daemon, json!({"limit": 20}));
        let page: CatalogPage = serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(page.sections[0].kind, section_kinds::MIX_LIST);
        assert_eq!(page.sections[0].next_cursor.as_deref(), Some("cur-mixes-2"));

        let response = call(&mut daemon, json!({"cursor": "cur-mixes-2"}));
        let page: CatalogPage = serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(page.sections[0].next_cursor, None);
        assert_eq!(page.sections[0].items[0].id, "mix-0002");
    }

    #[test]
    fn mixes_reject_invalid_limit_and_cursor() {
        let mut daemon = FakeDaemon::new();
        login(&mut daemon);
        for params in [json!({"limit": 0}), json!({"cursor": "desconhecido"})] {
            let response = call(&mut daemon, params);
            assert_eq!(
                response.error.map(|error| error.code),
                Some(error_codes::INVALID_REQUEST.to_owned())
            );
        }
    }
}
