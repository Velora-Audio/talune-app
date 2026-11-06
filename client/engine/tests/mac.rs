#![cfg(target_os = "macos")]

use std::sync::Arc;

use serde_json::Value;
use talune_engine_dispatch::Dispatcher;
use talune_player::{
    AudioFormat, LoadFuture, Output, OutputError, OutputFactory, OutputMode, Resolver,
};
use talune_protocol::payloads::DeviceInfo;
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
