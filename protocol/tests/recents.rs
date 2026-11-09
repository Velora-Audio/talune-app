use talune_protocol::payloads::{LibraryRecentsParams, LibraryRecentsResult};
use talune_protocol::{methods, Message};

const REQUEST: &str = include_str!("../fixtures/requests/library.recents.json");
const RESPONSE: &str = include_str!("../fixtures/responses/library.recents.json");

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
    assert_eq!(result.days[0].entries[0].plays, 8);
    assert_eq!(result.days[0].entries[0].tracks, vec![3001, 3002]);
    assert_eq!(result.days[1].entries[1].kind, "unknown");
    assert_eq!(result.days[1].entries[1].owner, None);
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
fn recents_carry_no_secrets() {
    for fixture in [REQUEST, RESPONSE] {
        let lowered = fixture.to_lowercase();
        for forbidden in ["token=", "signature", "x-amz", "bearer", "https://"] {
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
            methods::LIBRARY_RECENTS,
            params,
        )));
        let Message::Response(response) = messages.into_iter().next().unwrap() else {
            panic!("response esperado");
        };
        response
    }

    #[test]
    fn serves_days_and_validates_limits() {
        let mut daemon = FakeDaemon::new();
        let response = call(&mut daemon, json!({}));
        let result: LibraryRecentsResult =
            serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(result.days[0].entries[0].kind, "album");

        for params in [
            json!({"day_limit": 0}),
            json!({"day_limit": 101}),
            json!({"entry_limit": 0}),
            json!({"entry_limit": 101}),
        ] {
            let response = call(&mut daemon, params);
            assert_eq!(
                response.error.map(|error| error.code),
                Some(error_codes::INVALID_REQUEST.to_owned())
            );
        }
    }
}
