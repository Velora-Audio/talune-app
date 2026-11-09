use serde_json::json;
use talune_protocol::payloads::CatalogPage;
use talune_protocol::{catalog_feeds, section_layouts, Message};

const GUEST: &str = include_str!("../fixtures/responses/catalog.home.json");
const USER: &str = include_str!("../fixtures/responses/catalog.home.user.json");
const UPLOADS: &str = include_str!("../fixtures/responses/catalog.home.uploads.json");

fn page(fixture: &str) -> CatalogPage {
    let Message::Response(response) = Message::parse(fixture).unwrap() else {
        panic!("response esperado");
    };
    serde_json::from_value(response.result.unwrap()).unwrap()
}

#[test]
fn feeds_are_announced_per_audience() {
    assert_eq!(page(GUEST).feeds, vec!["for_you", "editorial"]);
    assert_eq!(page(USER).feeds, vec!["for_you", "editorial", "uploads"]);
    assert_eq!(catalog_feeds::ALL, &["for_you", "editorial", "uploads"]);
}

#[test]
fn feeds_are_optional_and_absent_by_default() {
    let page: CatalogPage = serde_json::from_value(json!({"sections": []})).unwrap();
    assert!(page.feeds.is_empty());
    let encoded = serde_json::to_value(&page).unwrap();
    assert!(encoded.get("feeds").is_none());
}

#[test]
fn uploads_fixture_uses_shortcut_and_upload_subtype() {
    let page = page(UPLOADS);
    let section = page.section("uploads.magazine").expect("seção");
    assert_eq!(section.layout.as_deref(), Some(section_layouts::SHORTCUT));
    assert_eq!(section.items[0].subtype.as_deref(), Some("upload"));
}

#[test]
fn feed_fixtures_carry_no_secrets() {
    for fixture in [GUEST, USER, UPLOADS] {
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
    use talune_protocol::{methods, Request, Response};

    fn call(daemon: &mut FakeDaemon, method: &str, params: serde_json::Value) -> Response {
        let messages = daemon.handle(Message::Request(Request::new(1, method, params)));
        let Message::Response(response) = messages.into_iter().next().unwrap() else {
            panic!("response esperado");
        };
        response
    }

    #[test]
    fn fake_home_hides_uploads_from_guests() {
        let mut daemon = FakeDaemon::new();
        let response = call(&mut daemon, methods::CATALOG_HOME, json!({}));
        let page: CatalogPage = serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(page.feeds, vec!["for_you", "editorial"]);

        call(&mut daemon, methods::AUTH_LOGIN, json!({}));
        daemon.complete_login();
        let response = call(&mut daemon, methods::CATALOG_HOME, json!({}));
        let page: CatalogPage = serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(page.feeds, vec!["for_you", "editorial", "uploads"]);
    }
}
