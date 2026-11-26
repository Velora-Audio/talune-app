use serde_json::json;
use talune_protocol::payloads::{
    CacheClearResult, CachePruneResult, CacheScopeParams, CacheStatsResult, SettingsGetParams,
    SettingsSetParams, SettingsValue,
};
use talune_protocol::{cache_scopes, capabilities, cover_settings, error_codes, Message};

const STATS_REQUEST: &str = include_str!("../fixtures/requests/cache.stats.covers.json");
const STATS_RESPONSE: &str = include_str!("../fixtures/responses/cache.stats.covers.json");
const PRUNE_REQUEST: &str = include_str!("../fixtures/requests/cache.prune.covers.json");
const PRUNE_RESPONSE: &str = include_str!("../fixtures/responses/cache.prune.covers.json");
const CLEAR_REQUEST: &str = include_str!("../fixtures/requests/cache.clear.covers.json");
const CLEAR_RESPONSE: &str = include_str!("../fixtures/responses/cache.clear.covers.json");
const BUDGET_REQUEST: &str =
    include_str!("../fixtures/requests/settings.get.cover_cache_budget.json");
const BUDGET_RESPONSE: &str =
    include_str!("../fixtures/responses/settings.get.cover_cache_budget.json");
const BUDGET_SET_REQUEST: &str =
    include_str!("../fixtures/requests/settings.set.cover_cache_budget.json");
const BUDGET_SET_RESPONSE: &str =
    include_str!("../fixtures/responses/settings.set.cover_cache_budget.json");
const BUDGET_SET_INVALID: &str =
    include_str!("../fixtures/responses/settings.set.cover_cache_budget_invalid.json");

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
fn scopes_are_extensible_with_audio_as_default() {
    assert_eq!(cache_scopes::ALL, &["audio", "covers"]);
    assert!(cache_scopes::is_known("audio"));
    assert!(cache_scopes::is_known("covers"));
    assert!(!cache_scopes::is_known("future"));
    assert_eq!(cache_scopes::parse(None), "audio");
    assert_eq!(cache_scopes::parse(Some("covers")), "covers");
    assert!(capabilities::ALL.contains(&capabilities::CACHE_COVERS));
}

#[test]
fn cache_fixtures_are_typed() {
    let stats_params: CacheScopeParams = params(STATS_REQUEST);
    assert_eq!(stats_params.scope(), "covers");
    let stats: CacheStatsResult = result(STATS_RESPONSE);
    assert_eq!(stats.files, 12);
    assert_eq!(stats.max_bytes, 1024 * 1024 * 1024);
    assert!(stats.oldest.is_some());

    let prune_params: CacheScopeParams = params(PRUNE_REQUEST);
    assert!(prune_params.is_known_scope());
    let prune: CachePruneResult = result(PRUNE_RESPONSE);
    assert_eq!(prune.removed, 4);

    let clear_params: CacheScopeParams = params(CLEAR_REQUEST);
    assert_eq!(clear_params.scope(), "covers");
    let clear: CacheClearResult = result(CLEAR_RESPONSE);
    assert_eq!(clear.removed, 12);
}

#[test]
fn budget_key_and_ladder_are_closed() {
    assert_eq!(cover_settings::KEY_CACHE_BUDGET_MB, "cover.cache_budget_mb");
    assert_eq!(cover_settings::CACHE_BUDGETS_MB, &[256, 1024, 10240, 30720]);
    assert_eq!(cover_settings::DEFAULT_CACHE_BUDGET_MB, 1024);
    assert!(cover_settings::is_cache_budget_mb(256));
    assert!(!cover_settings::is_cache_budget_mb(512));
    assert!(cover_settings::is_key(cover_settings::KEY_CACHE_BUDGET_MB));
}

#[test]
fn budget_fixtures_are_typed() {
    let get_params: SettingsGetParams = params(BUDGET_REQUEST);
    assert_eq!(get_params.key, cover_settings::KEY_CACHE_BUDGET_MB);
    let value: SettingsValue = result(BUDGET_RESPONSE);
    assert_eq!(value.value, json!(1024));

    let set_params: SettingsSetParams = params(BUDGET_SET_REQUEST);
    assert_eq!(set_params.value, json!(10240));
    let value: SettingsValue = result(BUDGET_SET_RESPONSE);
    assert_eq!(value.value, json!(10240));

    let Message::Response(response) = Message::parse(BUDGET_SET_INVALID).unwrap() else {
        panic!("response esperado");
    };
    assert_eq!(response.error.unwrap().code, error_codes::INVALID_REQUEST);
}

#[test]
fn quality_is_deprecated_to_maximum() {
    assert_eq!(cover_settings::DEFAULT_QUALITY, cover_settings::MAXIMUM);
    assert_eq!(
        cover_settings::QUALITIES,
        &["economy", "standard", "high", "maximum"]
    );
    assert!(cover_settings::is_quality("economy"));
}

#[test]
fn fixtures_carry_no_secrets() {
    for fixture in [
        STATS_REQUEST,
        STATS_RESPONSE,
        PRUNE_REQUEST,
        PRUNE_RESPONSE,
        CLEAR_REQUEST,
        CLEAR_RESPONSE,
        BUDGET_REQUEST,
        BUDGET_RESPONSE,
        BUDGET_SET_REQUEST,
        BUDGET_SET_RESPONSE,
        BUDGET_SET_INVALID,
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
    use talune_protocol::{methods, Request, Response};

    fn call(daemon: &mut FakeDaemon, method: &str, params: serde_json::Value) -> Response {
        let messages = daemon.handle(Message::Request(Request::new(1, method, params)));
        let Message::Response(response) = messages.into_iter().next().unwrap() else {
            panic!("response esperado");
        };
        response
    }

    #[test]
    fn covers_use_the_configured_budget() {
        let mut daemon = FakeDaemon::new();
        let response = call(
            &mut daemon,
            methods::CACHE_STATS,
            json!({"scope": "covers"}),
        );
        let stats: CacheStatsResult = serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(stats.max_bytes, 1024 * 1024 * 1024);

        let response = call(
            &mut daemon,
            methods::SETTINGS_SET,
            json!({"key": "cover.cache_budget_mb", "value": 10240}),
        );
        assert_eq!(response.result.unwrap()["value"], 10240);
        let response = call(
            &mut daemon,
            methods::CACHE_STATS,
            json!({"scope": "covers"}),
        );
        let stats: CacheStatsResult = serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(stats.max_bytes, 10240 * 1024 * 1024);
    }

    #[test]
    fn audio_scope_keeps_the_previous_shape() {
        let mut daemon = FakeDaemon::new();
        for params in [json!({}), json!({"scope": "audio"})] {
            let response = call(&mut daemon, methods::CACHE_STATS, params);
            assert!(response.error.is_none());
        }
        let response = call(&mut daemon, methods::CACHE_PRUNE, json!({}));
        let prune: CachePruneResult = serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(prune.removed, 0);
        let response = call(&mut daemon, methods::CACHE_CLEAR, json!({}));
        let clear: CacheClearResult = serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(clear.removed, 0);
    }

    #[test]
    fn unknown_scope_and_budget_are_invalid() {
        let mut daemon = FakeDaemon::new();
        for method in [
            methods::CACHE_STATS,
            methods::CACHE_PRUNE,
            methods::CACHE_CLEAR,
        ] {
            let response = call(&mut daemon, method, json!({"scope": "future"}));
            assert_eq!(
                response.error.map(|error| error.code),
                Some(error_codes::INVALID_REQUEST.to_owned())
            );
        }
        for value in [json!(512), json!("1024"), json!(-1)] {
            let response = call(
                &mut daemon,
                methods::SETTINGS_SET,
                json!({"key": "cover.cache_budget_mb", "value": value}),
            );
            assert_eq!(
                response.error.map(|error| error.code),
                Some(error_codes::INVALID_REQUEST.to_owned())
            );
        }
    }

    #[test]
    fn legacy_quality_values_are_accepted_but_effective_maximum() {
        let mut daemon = FakeDaemon::new();
        for value in ["economy", "standard", "high", "maximum"] {
            let response = call(
                &mut daemon,
                methods::SETTINGS_SET,
                json!({"key": "cover.quality", "value": value}),
            );
            assert_eq!(response.result.unwrap()["value"], "maximum");
        }
        let response = call(
            &mut daemon,
            methods::SETTINGS_GET,
            json!({"key": "cover.quality"}),
        );
        assert_eq!(response.result.unwrap()["value"], "maximum");
    }
}
