#![cfg(target_os = "macos")]

use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;
use talune_engine_dispatch::Dispatcher;
use talune_player::{
    AudioFormat, LoadFuture, Output, OutputError, OutputFactory, OutputMode, PlayRequest,
    PlayerEvent, Resolver,
};
use talune_protocol::payloads::{DeviceInfo, QueueSource, TrackEnded};
use taluned_win::MacEngine;

struct StubFactory;

impl OutputFactory for StubFactory {
    fn open(
        &mut self,
        _format: AudioFormat,
        _device: Option<&str>,
        _mode: OutputMode,
    ) -> Result<Box<dyn Output>, OutputError> {
        Err(OutputError::Other("sem saída".to_string()))
    }

    fn devices(&self) -> Result<Vec<DeviceInfo>, OutputError> {
        Ok(Vec::new())
    }
}

struct StubResolver;

impl Resolver for StubResolver {
    fn load(&self, _track: i64, _quality: &str) -> LoadFuture {
        Box::pin(async { Err(anyhow::anyhow!("sem faixa")) })
    }
}

fn engine() -> MacEngine {
    MacEngine::with_factory(Box::new(StubFactory), Arc::new(StubResolver)).expect("engine de teste")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_reaches_the_dispatcher_without_a_pipe() {
    let engine = engine();
    let reply = engine
        .dispatch("status", &Value::Null)
        .await
        .expect("status");
    let expected = serde_json::to_value(engine.player().snapshot()).expect("instantâneo");
    assert_eq!(reply, expected);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn queue_get_reaches_the_dispatcher_without_a_pipe() {
    let engine = engine();
    let reply = engine
        .dispatch("queue.get", &Value::Null)
        .await
        .expect("fila");
    assert!(reply.get("tracks").is_some());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unknown_methods_keep_the_protocol_error() {
    let engine = engine();
    let error = engine
        .dispatch("settings.get", &Value::Null)
        .await
        .expect_err("método ausente");
    assert_eq!(error.code, "unsupported_method");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dispatcher_is_shared_between_engine_and_handle() {
    let engine = engine();
    let direct: Arc<Dispatcher> = engine.dispatcher().clone();
    let reply = direct
        .dispatch("status", &Value::Null)
        .await
        .expect("status");
    let expected = serde_json::to_value(engine.player().snapshot()).expect("instantâneo");
    assert_eq!(reply, expected);
    assert!(engine.capabilities().is_empty());
}

fn play_request(source: Option<QueueSource>) -> PlayRequest {
    PlayRequest {
        tracks: vec![42],
        index: 0,
        quality: None,
        device: None,
        autoplay: false,
        exclusive: false,
        start_seconds: 0.0,
        max_seconds: None,
        source,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn player_events_reach_subscribers_without_a_pipe() {
    let engine = engine();
    let mut events = engine.player().subscribe();
    engine.player().play(play_request(None));

    let changed = tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            match events.recv().await.expect("canal aberto") {
                PlayerEvent::QueueChanged(changed) => break changed,
                _ => continue,
            }
        }
    })
    .await
    .expect("evento em tempo");
    assert_eq!(changed.length, 1);
    assert_eq!(changed.index, 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dispatcher_publishes_recents_after_a_completed_play() {
    let engine = engine();
    let dir = std::env::temp_dir().join(format!("talune-mac-recents-{}", std::process::id()));
    let dispatcher =
        Dispatcher::new(engine.player().clone()).with_library(dir.join("library.sqlite"));
    let mut events = dispatcher.subscribe_events();
    engine.player().play(play_request(Some(QueueSource {
        kind: String::from("album"),
        title: String::from("Maré de Vidro"),
        item_type: Some(String::from("album")),
        item_id: Some(String::from("10")),
    })));
    dispatcher.observe_player_event(&PlayerEvent::TrackEnded(TrackEnded {
        track_id: 42,
        seconds: 180.0,
        completed: true,
    }));

    let event = tokio::time::timeout(Duration::from_secs(2), events.recv())
        .await
        .expect("evento em tempo")
        .expect("canal aberto");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(
        event.method,
        talune_protocol::events::LIBRARY_RECENTS_CHANGED
    );
    assert_eq!(event.params, serde_json::json!({}));
}
