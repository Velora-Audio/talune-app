#![cfg(windows)]

use std::sync::Arc;

use serde_json::{json, Value};
use talune_audio_sidecar::{channel, serve};
use talune_engine_dispatch::Dispatcher;
use talune_player::{
    AudioFormat, LoadFuture, Output, OutputError, OutputFactory, OutputMode, Player, Resolver,
};
use talune_protocol::methods;
use talune_protocol::payloads::DeviceInfo;
use taluned_win::{server_options, DispatchPort, EngineSnapshot};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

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

struct Harness {
    player: Arc<Player>,
    dispatcher: Arc<Dispatcher>,
}

impl Harness {
    fn stopped() -> Self {
        let player = Arc::new(
            Player::new(
                Box::new(StubFactory),
                Arc::new(StubResolver),
                tokio::runtime::Handle::current(),
            )
            .expect("player de teste"),
        );
        let dispatcher = Arc::new(Dispatcher::new(player.clone()));
        Self { player, dispatcher }
    }
}

struct Wire {
    reader: BufReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
    writer: tokio::io::WriteHalf<tokio::io::DuplexStream>,
}

impl Wire {
    async fn send(&mut self, body: Value) {
        let mut line = serde_json::to_string(&body).expect("linha");
        line.push('\n');
        self.writer
            .write_all(line.as_bytes())
            .await
            .expect("escrita");
    }

    async fn receive(&mut self) -> Value {
        let mut line = String::new();
        let read = self.reader.read_line(&mut line).await.expect("leitura");
        assert!(read > 0);
        serde_json::from_str(&line).expect("mensagem")
    }
}

async fn connected(harness: &Harness) -> (Wire, tokio::task::JoinHandle<std::io::Result<()>>) {
    let (client_stream, server_stream) = tokio::io::duplex(64 * 1024);
    let (handle, commands) = channel();
    let _handle = handle;
    let task = tokio::spawn(serve(
        server_stream,
        EngineSnapshot::new(harness.dispatcher.clone()),
        DispatchPort::new(harness.dispatcher.clone()),
        commands,
        server_options(&harness.dispatcher),
    ));
    let (read_half, writer) = tokio::io::split(client_stream);
    let mut wire = Wire {
        reader: BufReader::new(read_half),
        writer,
    };
    let hello = wire.receive().await;
    assert_eq!(hello.get("type"), Some(&json!("hello")));
    let protocol = hello.get("protocol").cloned().expect("protocolo");
    let capabilities = hello.get("capabilities").cloned().expect("capacidades");
    wire.send(json!({
        "type": "hello",
        "protocol": protocol,
        "client": {"name": "taluned-win-test", "version": "0.1.0"},
        "capabilities": capabilities,
    }))
    .await;
    (wire, task)
}

async fn open(wire: &mut Wire) -> Value {
    wire.send(json!({
        "type": "request",
        "id": 1,
        "method": "session.open",
        "params": {},
    }))
    .await;
    let reply = wire.receive().await;
    assert_eq!(reply.get("type"), Some(&json!("response")));
    assert_eq!(reply.get("id"), Some(&json!(1)));
    assert!(reply.get("error").is_none());
    reply.get("result").cloned().expect("resultado")
}

async fn call(wire: &mut Wire, id: u64, method: &str) -> Value {
    wire.send(json!({
        "type": "request",
        "id": id,
        "method": method,
        "params": {},
    }))
    .await;
    let reply = wire.receive().await;
    assert_eq!(reply.get("type"), Some(&json!("response")));
    assert_eq!(reply.get("id"), Some(&json!(id)));
    reply
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn open_returns_the_dispatcher_snapshot() {
    let harness = Harness::stopped();
    let expected_status = serde_json::to_value(harness.player.snapshot()).expect("instantâneo");
    let expected_queue = harness
        .dispatcher
        .dispatch(methods::QUEUE_GET, &Value::Null)
        .await
        .expect("fila");
    let (mut wire, task) = connected(&harness).await;
    let result = open(&mut wire).await;
    assert_eq!(result.get("seq"), Some(&json!(0)));
    let state = result.get("state").expect("estado");
    assert_eq!(state.get("status"), Some(&expected_status));
    assert_eq!(state.get("queue"), Some(&expected_queue));
    assert!(result
        .get("session_id")
        .and_then(Value::as_str)
        .is_some_and(|session| !session.is_empty()));
    task.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn domain_requests_reach_the_dispatcher() {
    let harness = Harness::stopped();
    let (mut wire, task) = connected(&harness).await;
    let _ = open(&mut wire).await;
    let reply = call(&mut wire, 7, methods::STATUS).await;
    assert!(reply.get("error").is_none());
    let expected = serde_json::to_value(harness.player.snapshot()).expect("instantâneo");
    assert_eq!(reply.get("result"), Some(&expected));
    task.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unknown_methods_keep_the_protocol_error() {
    let harness = Harness::stopped();
    let (mut wire, task) = connected(&harness).await;
    let _ = open(&mut wire).await;
    let reply = call(&mut wire, 8, "settings.get").await;
    let error = reply.get("error").expect("erro");
    assert_eq!(error.get("code"), Some(&json!("unsupported_method")));
    task.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn equip_advertises_images_videos_and_settings_through_the_pipe_options() {
    let player = Arc::new(
        Player::new(
            Box::new(StubFactory),
            Arc::new(StubResolver),
            tokio::runtime::Handle::current(),
        )
        .expect("player de teste"),
    );
    let dispatcher = taluned_win::media::equip(Dispatcher::new(player));
    let options = server_options(&dispatcher);
    for capability in ["images", "videos", "settings"] {
        assert!(
            dispatcher
                .capabilities()
                .iter()
                .any(|name| name == capability),
            "{capability}"
        );
        assert!(
            options.capabilities.iter().any(|name| name == capability),
            "{capability}"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capabilities_union_carries_session_and_dispatch() {
    let harness = Harness::stopped();
    let options = server_options(&harness.dispatcher);
    assert!(options
        .capabilities
        .iter()
        .any(|capability| capability == "session.v1"));
    for capability in harness.dispatcher.capabilities() {
        assert!(options.capabilities.contains(&capability));
    }
}
