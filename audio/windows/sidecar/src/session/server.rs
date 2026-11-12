use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use tokio::io::{AsyncRead, AsyncWrite, BufReader};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

use super::domain::{DomainHandler, NullHandler};
use super::frame::{write_message, FrameReader};
use super::protocol::{
    errors, events, family_of, methods, Hello, Message, Negotiated, Peer, ProtocolError, Request,
    Response, FAMILIES, PROTOCOL_MAJOR, SERVER_CAPABILITIES,
};
use super::state::SnapshotSource;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionCommand {
    Event { method: String, params: Value },
    Shutdown { reason: String, retryable: bool },
}

#[derive(Clone, Debug)]
pub struct SessionHandle {
    sender: UnboundedSender<SessionCommand>,
}

impl SessionHandle {
    pub fn emit(&self, method: impl Into<String>, params: Value) -> bool {
        self.sender
            .send(SessionCommand::Event {
                method: method.into(),
                params,
            })
            .is_ok()
    }

    pub fn shutdown(&self, reason: impl Into<String>, retryable: bool) -> bool {
        self.sender
            .send(SessionCommand::Shutdown {
                reason: reason.into(),
                retryable,
            })
            .is_ok()
    }

    pub fn is_closed(&self) -> bool {
        self.sender.is_closed()
    }
}

pub fn channel() -> (SessionHandle, UnboundedReceiver<SessionCommand>) {
    let (sender, receiver) = mpsc::unbounded_channel();
    (SessionHandle { sender }, receiver)
}

#[derive(Clone, Debug)]
pub struct ServerOptions {
    pub peer: Peer,
    pub capabilities: Vec<String>,
}

impl Default for ServerOptions {
    fn default() -> Self {
        Self {
            peer: Peer {
                name: "talune-audio-sidecar".to_owned(),
                version: env!("CARGO_PKG_VERSION").to_owned(),
                pid: Some(std::process::id()),
            },
            capabilities: SERVER_CAPABILITIES
                .iter()
                .map(|capability| (*capability).to_owned())
                .collect(),
        }
    }
}

pub async fn serve<S, P, H>(
    stream: S,
    source: P,
    handler: H,
    mut commands: UnboundedReceiver<SessionCommand>,
    options: ServerOptions,
) -> io::Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
    P: SnapshotSource,
    H: DomainHandler,
{
    let (read_half, mut writer) = tokio::io::split(stream);
    let mut reader = FrameReader::new(BufReader::new(read_half));
    let hello = Hello::server(options.peer.clone(), options.capabilities.clone());
    write_message(&mut writer, &Message::Hello(hello)).await?;
    let client = match reader.next_message().await? {
        Some(Message::Hello(hello)) => hello,
        _ => return Ok(()),
    };
    if client.protocol.major != PROTOCOL_MAJOR {
        let error = ProtocolError::new(errors::UNSUPPORTED_CAPABILITY, "protocolo incompatível");
        write_message(&mut writer, &Message::Response(Response::error(0, error))).await?;
        return Ok(());
    }
    let negotiated = Negotiated::between(&options.capabilities, &client.capabilities);
    let mut connection = Connection {
        source,
        handler,
        negotiated,
        session: None,
        subscription: Vec::new(),
        seq: 0,
    };
    let mut commands_open = true;
    loop {
        tokio::select! {
            biased;
            command = commands.recv(), if commands_open => match command {
                Some(SessionCommand::Event { method, params }) => {
                    connection.emit(&mut writer, &method, params).await?;
                }
                Some(SessionCommand::Shutdown { reason, retryable }) => {
                    connection
                        .emit_shutdown(&mut writer, &reason, retryable)
                        .await?;
                    return Ok(());
                }
                None => commands_open = false,
            },
            incoming = reader.next_message() => match incoming {
                Ok(Some(Message::Request(request))) => {
                    if connection
                        .handle_request(&mut writer, &mut commands, request)
                        .await?
                        == Flow::Close
                    {
                        return Ok(());
                    }
                }
                Ok(Some(_)) => {}
                Ok(None) | Err(_) => return Ok(()),
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Flow {
    Continue,
    Close,
}

struct Connection<P, H = NullHandler> {
    source: P,
    handler: H,
    negotiated: Negotiated,
    session: Option<String>,
    subscription: Vec<String>,
    seq: u64,
}

impl<P: SnapshotSource, H: DomainHandler> Connection<P, H> {
    async fn handle_request<W>(
        &mut self,
        writer: &mut W,
        commands: &mut UnboundedReceiver<SessionCommand>,
        request: Request,
    ) -> io::Result<Flow>
    where
        W: AsyncWrite + Unpin,
    {
        let id = request.id;
        if request.method == methods::PING {
            self.respond_ok(writer, id, json!({"pong": true})).await?;
            return Ok(Flow::Continue);
        }
        if !request.method.starts_with("session.") {
            return match self.handler.handle(&request.method, &request.params) {
                Ok(result) => {
                    self.respond_ok(writer, id, result).await?;
                    Ok(Flow::Continue)
                }
                Err(error) => self.reject(writer, id, &error.code, &error.message).await,
            };
        }
        if !self.negotiated.supports("session") {
            return self
                .reject(
                    writer,
                    id,
                    errors::UNSUPPORTED_CAPABILITY,
                    "sessão não negociada",
                )
                .await;
        }
        match request.method.as_str() {
            methods::OPEN => self.open(writer, id).await,
            methods::SUBSCRIBE => self.subscribe(writer, id, &request.params).await,
            methods::RESYNC => self.resync(writer, id, &request.params).await,
            methods::CLOSE => self.close(writer, commands, id, &request.params).await,
            _ => {
                self.reject(
                    writer,
                    id,
                    errors::UNSUPPORTED_METHOD,
                    "método não suportado",
                )
                .await
            }
        }
    }

    async fn open<W>(&mut self, writer: &mut W, id: u64) -> io::Result<Flow>
    where
        W: AsyncWrite + Unpin,
    {
        if self.session.is_some() {
            return self
                .reject(writer, id, errors::INVALID_REQUEST, "sessão já aberta")
                .await;
        }
        let Ok(snapshot) = self.source.snapshot() else {
            return self
                .reject(writer, id, errors::INTERNAL, "falha ao montar o snapshot")
                .await;
        };
        let session_id = generate_session_id();
        let result = json!({
            "session_id": session_id,
            "seq": self.seq,
            "state": snapshot.into_state(),
            "capabilities": self.negotiated.advertised(),
        });
        self.session = Some(session_id);
        self.subscription.clear();
        self.respond_ok(writer, id, result).await?;
        Ok(Flow::Continue)
    }

    async fn subscribe<W>(&mut self, writer: &mut W, id: u64, params: &Value) -> io::Result<Flow>
    where
        W: AsyncWrite + Unpin,
    {
        if !self.matches_session(params) {
            return self
                .reject(writer, id, errors::INVALID_REQUEST, "sessão divergente")
                .await;
        }
        let Some(values) = params.get("families").and_then(Value::as_array) else {
            return self
                .reject(writer, id, errors::INVALID_REQUEST, "famílias ausentes")
                .await;
        };
        let mut accepted: Vec<String> = Vec::new();
        let mut dropped: Vec<String> = Vec::new();
        for value in values {
            let Some(family) = value.as_str() else {
                return self
                    .reject(writer, id, errors::INVALID_REQUEST, "família inválida")
                    .await;
            };
            if FAMILIES.contains(&family) {
                if !accepted.iter().any(|candidate| candidate == family) {
                    accepted.push(family.to_owned());
                }
            } else if !dropped.iter().any(|candidate| candidate == family) {
                dropped.push(family.to_owned());
            }
        }
        self.subscription = accepted.clone();
        let result = json!({
            "session_id": self.current_session(),
            "accepted": accepted,
            "dropped": dropped,
        });
        self.respond_ok(writer, id, result).await?;
        Ok(Flow::Continue)
    }

    async fn resync<W>(&mut self, writer: &mut W, id: u64, params: &Value) -> io::Result<Flow>
    where
        W: AsyncWrite + Unpin,
    {
        if !self.matches_session(params) {
            return self
                .reject(writer, id, errors::INVALID_REQUEST, "sessão divergente")
                .await;
        }
        let Ok(snapshot) = self.source.snapshot() else {
            return self
                .reject(writer, id, errors::INTERNAL, "falha ao montar o snapshot")
                .await;
        };
        let result = json!({
            "session_id": self.current_session(),
            "seq": self.seq,
            "state": snapshot.into_state(),
            "reason": "resync",
        });
        self.respond_ok(writer, id, result).await?;
        Ok(Flow::Continue)
    }

    async fn close<W>(
        &mut self,
        writer: &mut W,
        commands: &mut UnboundedReceiver<SessionCommand>,
        id: u64,
        params: &Value,
    ) -> io::Result<Flow>
    where
        W: AsyncWrite + Unpin,
    {
        if !self.matches_session(params) {
            return self
                .reject(writer, id, errors::INVALID_REQUEST, "sessão divergente")
                .await;
        }
        self.flush_pending(writer, commands).await?;
        self.respond_ok(writer, id, json!({"session_id": self.current_session()}))
            .await?;
        Ok(Flow::Close)
    }

    async fn flush_pending<W>(
        &mut self,
        writer: &mut W,
        commands: &mut UnboundedReceiver<SessionCommand>,
    ) -> io::Result<()>
    where
        W: AsyncWrite + Unpin,
    {
        while let Ok(command) = commands.try_recv() {
            match command {
                SessionCommand::Event { method, params } => {
                    self.emit(writer, &method, params).await?;
                }
                SessionCommand::Shutdown { reason, retryable } => {
                    self.emit_shutdown(writer, &reason, retryable).await?;
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    async fn emit<W>(&mut self, writer: &mut W, method: &str, params: Value) -> io::Result<()>
    where
        W: AsyncWrite + Unpin,
    {
        if self.session.is_none()
            || !self
                .subscription
                .iter()
                .any(|family| family == family_of(method))
        {
            return Ok(());
        }
        self.seq += 1;
        let event = super::protocol::Event::with_seq(self.seq, method, params);
        write_message(writer, &Message::Event(event)).await
    }

    async fn emit_shutdown<W>(
        &mut self,
        writer: &mut W,
        reason: &str,
        retryable: bool,
    ) -> io::Result<()>
    where
        W: AsyncWrite + Unpin,
    {
        if self.session.is_none() {
            return Ok(());
        }
        self.seq += 1;
        let event = super::protocol::Event::with_seq(
            self.seq,
            events::SHUTDOWN,
            json!({
                "session_id": self.current_session(),
                "reason": reason,
                "retryable": retryable,
            }),
        );
        write_message(writer, &Message::Event(event)).await
    }

    fn matches_session(&self, params: &Value) -> bool {
        let Some(expected) = self.session.as_deref() else {
            return false;
        };
        params.get("session_id").and_then(Value::as_str) == Some(expected)
    }

    fn current_session(&self) -> &str {
        self.session.as_deref().unwrap_or_default()
    }

    async fn respond_ok<W>(&self, writer: &mut W, id: u64, result: Value) -> io::Result<()>
    where
        W: AsyncWrite + Unpin,
    {
        write_message(writer, &Message::Response(Response::ok(id, result))).await
    }

    async fn reject<W>(
        &self,
        writer: &mut W,
        id: u64,
        code: &str,
        message: &str,
    ) -> io::Result<Flow>
    where
        W: AsyncWrite + Unpin,
    {
        let error = ProtocolError::new(code, message);
        write_message(writer, &Message::Response(Response::error(id, error))).await?;
        Ok(Flow::Continue)
    }
}

fn generate_session_id() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("talune-{:x}-{:x}-{:x}", std::process::id(), nanos, counter)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicUsize;
    use std::sync::{Arc, Mutex};

    use serde_json::json;
    use tokio::io::{duplex, DuplexStream, ReadHalf, WriteHalf};
    use tokio::sync::mpsc::unbounded_channel;
    use tokio::task::JoinHandle;

    use super::*;
    use crate::session::protocol::{capabilities, Event, ProtocolVersion};
    use crate::session::state::{Snapshot, SnapshotError};
    use crate::DomainError;

    const WINDOW: usize = 64 * 1024;

    struct TestClient {
        reader: FrameReader<BufReader<ReadHalf<DuplexStream>>>,
        writer: WriteHalf<DuplexStream>,
    }

    impl TestClient {
        async fn send(&mut self, message: Message) {
            write_message(&mut self.writer, &message)
                .await
                .expect("escrita");
        }

        async fn read(&mut self) -> Message {
            self.reader
                .next_message()
                .await
                .expect("frame")
                .expect("mensagem")
        }

        async fn read_optional(&mut self) -> Option<Message> {
            self.reader.next_message().await.expect("frame")
        }

        async fn request(&mut self, id: u64, method: &str, params: Value) {
            self.send(Message::Request(Request {
                id,
                method: method.to_owned(),
                params,
            }))
            .await;
        }
    }

    fn response(message: Message) -> Response {
        match message {
            Message::Response(response) => response,
            other => panic!("esperava response: {other:?}"),
        }
    }

    fn event(message: Message) -> Event {
        match message {
            Message::Event(event) => event,
            other => panic!("esperava event: {other:?}"),
        }
    }

    fn client_hello(capabilities: &[&str]) -> Hello {
        Hello {
            protocol: ProtocolVersion::current(),
            server: None,
            client: Some(Peer {
                name: "talune-engine-pipe-test".to_owned(),
                version: "0.1.0".to_owned(),
                pid: None,
            }),
            capabilities: capabilities
                .iter()
                .map(|capability| (*capability).to_owned())
                .collect(),
        }
    }

    async fn connect<P: SnapshotSource>(
        source: P,
        client_capabilities: &[&str],
    ) -> (TestClient, SessionHandle, JoinHandle<io::Result<()>>) {
        connect_handled(source, NullHandler, client_capabilities).await
    }

    async fn connect_handled<P: SnapshotSource, H: DomainHandler>(
        source: P,
        handler: H,
        client_capabilities: &[&str],
    ) -> (TestClient, SessionHandle, JoinHandle<io::Result<()>>) {
        let (client_stream, server_stream) = duplex(WINDOW);
        let (handle, commands) = channel();
        let task = tokio::spawn(serve(
            server_stream,
            source,
            handler,
            commands,
            ServerOptions::default(),
        ));
        let (read_half, writer) = tokio::io::split(client_stream);
        let mut client = TestClient {
            reader: FrameReader::new(BufReader::new(read_half)),
            writer,
        };
        let hello = client.read().await;
        let Message::Hello(hello) = hello else {
            panic!("esperava hello");
        };
        assert!(hello.server.is_some());
        assert!(hello
            .capabilities
            .iter()
            .any(|value| value == capabilities::SESSION));
        client
            .send(Message::Hello(client_hello(client_capabilities)))
            .await;
        (client, handle, task)
    }

    fn open_params() -> Value {
        json!({
            "client": {"name": "talune-engine-pipe-test", "version": "0.1.0", "pid": null},
            "protocol": {"major": 1, "minor": 12},
            "capabilities": SERVER_CAPABILITIES,
        })
    }

    fn session_of(response: &Response) -> String {
        response
            .result
            .as_ref()
            .and_then(|result| result.get("session_id"))
            .and_then(Value::as_str)
            .expect("session_id")
            .to_owned()
    }

    #[derive(Default)]
    struct CountingSource {
        calls: Arc<AtomicUsize>,
    }

    impl SnapshotSource for CountingSource {
        fn snapshot(&self) -> Result<Snapshot, SnapshotError> {
            let call = self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(Snapshot::new(
                json!({"status": "Playing", "call": call}),
                json!({"tracks": [123], "index": 0}),
            ))
        }
    }

    struct FailingSource;

    impl SnapshotSource for FailingSource {
        fn snapshot(&self) -> Result<Snapshot, SnapshotError> {
            Err(SnapshotError)
        }
    }

    struct BlockingSource {
        block_from: usize,
        calls: AtomicUsize,
        started: UnboundedSender<()>,
        release: Mutex<std::sync::mpsc::Receiver<()>>,
    }

    impl SnapshotSource for BlockingSource {
        fn snapshot(&self) -> Result<Snapshot, SnapshotError> {
            let call = self.calls.fetch_add(1, Ordering::SeqCst);
            if call >= self.block_from {
                let _ = self.started.send(());
                let release = self
                    .release
                    .lock()
                    .unwrap_or_else(|error| error.into_inner());
                let _ = release.recv();
            }
            Ok(Snapshot::new(
                json!({"status": "Playing", "call": call}),
                json!({"tracks": [], "index": 0}),
            ))
        }
    }

    async fn open(client: &mut TestClient) -> Response {
        client.request(1, methods::OPEN, open_params()).await;
        response(client.read().await)
    }

    async fn subscribe(client: &mut TestClient, id: u64, session: &str, families: &[&str]) {
        client
            .request(
                id,
                methods::SUBSCRIBE,
                json!({"session_id": session, "families": families}),
            )
            .await;
        let reply = response(client.read().await);
        assert!(reply.error.is_none());
    }

    #[tokio::test]
    async fn open_returns_the_snapshot_with_a_fresh_session() {
        let (mut client, _handle, task) =
            connect(CountingSource::default(), SERVER_CAPABILITIES).await;
        let opened = open(&mut client).await;
        assert!(opened.error.is_none());
        let result = opened.result.as_ref().expect("resultado");
        assert_eq!(result.get("seq"), Some(&json!(0)));
        assert!(result
            .get("state")
            .and_then(|state| state.get("status"))
            .is_some());
        assert!(result
            .get("state")
            .and_then(|state| state.get("queue"))
            .is_some());
        let session = session_of(&opened);
        assert!(!session.is_empty());
        assert!(session.len() <= 128);
        assert!(!session.chars().any(char::is_control));
        task.abort();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_open_snapshot_precedes_an_event_produced_during_assembly() {
        let (started, mut started_rx) = unbounded_channel();
        let (release, release_rx) = std::sync::mpsc::channel();
        let source = BlockingSource {
            block_from: 0,
            calls: AtomicUsize::new(0),
            started,
            release: Mutex::new(release_rx),
        };
        let (mut client, handle, task) = connect(source, SERVER_CAPABILITIES).await;
        client.request(1, methods::OPEN, open_params()).await;
        started_rx.recv().await.expect("montagem iniciada");
        assert!(handle.emit("playback.state", json!({"status": "Paused"})));
        release.send(()).expect("liberar");
        let opened = response(client.read().await);
        let session = session_of(&opened);
        subscribe(&mut client, 2, &session, &["playback"]).await;
        assert!(handle.emit("playback.state", json!({"status": "Playing"})));
        let first = event(client.read().await);
        assert_eq!(first.seq, Some(1));
        assert_eq!(first.params.get("status"), Some(&json!("Playing")));
        task.abort();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn an_event_produced_during_resync_assembly_is_written_after_the_snapshot() {
        let (started, mut started_rx) = unbounded_channel();
        let (release, release_rx) = std::sync::mpsc::channel();
        let source = BlockingSource {
            block_from: 1,
            calls: AtomicUsize::new(0),
            started,
            release: Mutex::new(release_rx),
        };
        let (mut client, handle, task) = connect(source, SERVER_CAPABILITIES).await;
        let opened = open(&mut client).await;
        let session = session_of(&opened);
        subscribe(&mut client, 2, &session, &["playback"]).await;
        assert!(handle.emit("playback.state", json!({"status": "Playing"})));
        assert_eq!(event(client.read().await).seq, Some(1));
        client
            .request(
                3,
                methods::RESYNC,
                json!({
                    "session_id": session,
                    "last_seq": 1,
                    "received_seq": 1,
                    "reason": "seq_gap",
                }),
            )
            .await;
        started_rx.recv().await.expect("montagem iniciada");
        assert!(handle.emit("playback.state", json!({"status": "Paused"})));
        release.send(()).expect("liberar");
        let resynced = response(client.read().await);
        assert_eq!(resynced.id, 3);
        assert_eq!(
            resynced
                .result
                .as_ref()
                .and_then(|result| result.get("seq")),
            Some(&json!(1))
        );
        let queued = event(client.read().await);
        assert_eq!(queued.seq, Some(2));
        assert_eq!(queued.params.get("status"), Some(&json!("Paused")));
        task.abort();
    }

    #[tokio::test]
    async fn seq_is_continuous_when_a_family_is_filtered_out() {
        let (mut client, handle, task) =
            connect(CountingSource::default(), SERVER_CAPABILITIES).await;
        let opened = open(&mut client).await;
        let session = session_of(&opened);
        subscribe(&mut client, 2, &session, &["playback"]).await;
        assert!(handle.emit("position", json!({"position_ms": 10})));
        assert!(handle.emit("playback.state", json!({"status": "Playing"})));
        let first = event(client.read().await);
        assert_eq!(first.seq, Some(1));
        assert_eq!(first.method, "playback.state");
        assert!(handle.emit("queue.changed", json!({"length": 1, "index": 0})));
        assert!(handle.emit("playback.denied", json!({"reason": "preview"})));
        let second = event(client.read().await);
        assert_eq!(second.seq, Some(2));
        assert_eq!(second.method, "playback.denied");
        task.abort();
    }

    #[tokio::test]
    async fn resync_returns_a_fresh_snapshot_and_a_higher_seq() {
        let source = CountingSource::default();
        let calls = source.calls.clone();
        let (mut client, handle, task) = connect(source, SERVER_CAPABILITIES).await;
        let opened = open(&mut client).await;
        let session = session_of(&opened);
        assert_eq!(
            opened
                .result
                .as_ref()
                .and_then(|result| result.get("state"))
                .and_then(|state| state.get("status"))
                .and_then(|status| status.get("call")),
            Some(&json!(0))
        );
        subscribe(&mut client, 2, &session, &["playback"]).await;
        assert!(handle.emit("playback.state", json!({"status": "Playing"})));
        assert!(handle.emit("playback.state", json!({"status": "Paused"})));
        assert_eq!(event(client.read().await).seq, Some(1));
        assert_eq!(event(client.read().await).seq, Some(2));
        client
            .request(
                3,
                methods::RESYNC,
                json!({"session_id": session, "last_seq": 2, "received_seq": 2, "reason": "seq_gap"}),
            )
            .await;
        let resynced = response(client.read().await);
        let result = resynced.result.as_ref().expect("resultado");
        assert_eq!(result.get("seq"), Some(&json!(2)));
        assert_eq!(
            result
                .get("state")
                .and_then(|state| state.get("status"))
                .and_then(|status| status.get("call")),
            Some(&json!(1))
        );
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert!(handle.emit("playback.state", json!({"status": "Playing"})));
        assert_eq!(event(client.read().await).seq, Some(3));
        task.abort();
    }

    #[tokio::test]
    async fn subscribe_reports_unknown_families_and_filters_events() {
        let (mut client, handle, task) =
            connect(CountingSource::default(), SERVER_CAPABILITIES).await;
        let opened = open(&mut client).await;
        let session = session_of(&opened);
        client
            .request(
                2,
                methods::SUBSCRIBE,
                json!({"session_id": session, "families": ["playback", "future"]}),
            )
            .await;
        let subscribed = response(client.read().await);
        let result = subscribed.result.as_ref().expect("resultado");
        assert_eq!(result.get("accepted"), Some(&json!(["playback"])));
        assert_eq!(result.get("dropped"), Some(&json!(["future"])));
        assert!(handle.emit("future.event", json!({})));
        assert!(handle.emit("playback.state", json!({"status": "Playing"})));
        let delivered = event(client.read().await);
        assert_eq!(delivered.seq, Some(1));
        assert_eq!(delivered.method, "playback.state");
        task.abort();
    }

    #[tokio::test]
    async fn shutdown_flushes_pending_events_before_closing() {
        let (mut client, handle, task) =
            connect(CountingSource::default(), SERVER_CAPABILITIES).await;
        let opened = open(&mut client).await;
        let session = session_of(&opened);
        subscribe(&mut client, 2, &session, &["playback"]).await;
        assert!(handle.emit("playback.state", json!({"status": "Playing"})));
        assert!(handle.emit("playback.state", json!({"status": "Paused"})));
        assert!(handle.shutdown("engine_stopping", true));
        assert_eq!(event(client.read().await).seq, Some(1));
        assert_eq!(event(client.read().await).seq, Some(2));
        let shutdown = event(client.read().await);
        assert_eq!(shutdown.method, events::SHUTDOWN);
        assert_eq!(shutdown.seq, Some(3));
        assert_eq!(
            shutdown.params.get("reason"),
            Some(&json!("engine_stopping"))
        );
        assert_eq!(shutdown.params.get("retryable"), Some(&json!(true)));
        assert_eq!(shutdown.params.get("session_id"), Some(&json!(session)));
        assert!(client.read_optional().await.is_none());
        task.await.expect("tarefa").expect("servidor");
    }

    #[tokio::test]
    async fn close_flushes_pending_events_before_the_response() {
        let (mut client, handle, task) =
            connect(CountingSource::default(), SERVER_CAPABILITIES).await;
        let opened = open(&mut client).await;
        let session = session_of(&opened);
        subscribe(&mut client, 2, &session, &["playback"]).await;
        assert!(handle.emit("playback.state", json!({"status": "Playing"})));
        client
            .request(
                3,
                methods::CLOSE,
                json!({"session_id": session, "reason": "client_stopping"}),
            )
            .await;
        let pending = event(client.read().await);
        assert_eq!(pending.seq, Some(1));
        let closed = response(client.read().await);
        assert_eq!(closed.id, 3);
        assert!(closed.error.is_none());
        assert!(client.read_optional().await.is_none());
        task.await.expect("tarefa").expect("servidor");
    }

    #[tokio::test]
    async fn a_divergent_session_id_is_rejected_without_closing() {
        let (mut client, _handle, task) =
            connect(CountingSource::default(), SERVER_CAPABILITIES).await;
        let opened = open(&mut client).await;
        let session = session_of(&opened);
        client
            .request(
                2,
                methods::SUBSCRIBE,
                json!({"session_id": "outra", "families": ["playback"]}),
            )
            .await;
        let rejected = response(client.read().await);
        assert_eq!(
            rejected.error.as_ref().map(|error| error.code.as_str()),
            Some(errors::INVALID_REQUEST)
        );
        subscribe(&mut client, 3, &session, &["playback"]).await;
        task.abort();
    }

    #[tokio::test]
    async fn a_client_without_session_capability_gets_an_error_and_keeps_the_link() {
        let (mut client, _handle, task) = connect(CountingSource::default(), &["playback"]).await;
        client.request(1, methods::OPEN, open_params()).await;
        let rejected = response(client.read().await);
        assert_eq!(
            rejected.error.as_ref().map(|error| error.code.as_str()),
            Some(errors::UNSUPPORTED_CAPABILITY)
        );
        client.request(2, methods::PING, json!({})).await;
        let pong = response(client.read().await);
        assert_eq!(
            pong.result.as_ref().and_then(|result| result.get("pong")),
            Some(&json!(true))
        );
        task.abort();
    }

    #[tokio::test]
    async fn an_unknown_session_method_is_unsupported_and_does_not_close() {
        let (mut client, handle, task) =
            connect(CountingSource::default(), SERVER_CAPABILITIES).await;
        let opened = open(&mut client).await;
        let session = session_of(&opened);
        client.request(2, "session.unknown", json!({})).await;
        let rejected = response(client.read().await);
        assert_eq!(
            rejected.error.as_ref().map(|error| error.code.as_str()),
            Some(errors::UNSUPPORTED_METHOD)
        );
        subscribe(&mut client, 3, &session, &["playback"]).await;
        assert!(handle.emit("playback.state", json!({"status": "Playing"})));
        assert_eq!(event(client.read().await).seq, Some(1));
        task.abort();
    }

    #[tokio::test]
    async fn a_failing_snapshot_source_returns_internal_and_keeps_the_link() {
        let (mut client, _handle, task) = connect(FailingSource, SERVER_CAPABILITIES).await;
        client.request(1, methods::OPEN, open_params()).await;
        let rejected = response(client.read().await);
        assert_eq!(
            rejected.error.as_ref().map(|error| error.code.as_str()),
            Some(errors::INTERNAL)
        );
        client.request(2, methods::PING, json!({})).await;
        assert!(response(client.read().await).error.is_none());
        task.abort();
    }

    #[tokio::test]
    async fn events_before_open_are_not_delivered() {
        let (mut client, handle, task) =
            connect(CountingSource::default(), SERVER_CAPABILITIES).await;
        assert!(handle.emit("playback.state", json!({"status": "Playing"})));
        let opened = open(&mut client).await;
        let session = session_of(&opened);
        subscribe(&mut client, 2, &session, &["playback"]).await;
        assert!(handle.emit("playback.state", json!({"status": "Paused"})));
        assert_eq!(event(client.read().await).seq, Some(1));
        task.abort();
    }

    #[test]
    fn session_ids_are_unique_and_bounded() {
        let first = generate_session_id();
        let second = generate_session_id();
        assert_ne!(first, second);
        assert!(!first.is_empty());
        assert!(first.len() <= 128);
        assert!(!first.chars().any(char::is_control));
    }

    struct RecordingHandler {
        calls: Arc<Mutex<Vec<String>>>,
        fail_on: Option<String>,
    }

    impl DomainHandler for RecordingHandler {
        fn handle(&mut self, method: &str, params: &Value) -> Result<Value, DomainError> {
            self.calls
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .push(method.to_owned());
            if self.fail_on.as_deref() == Some(method) {
                return Err(DomainError::new("domain_denied", "bloqueado"));
            }
            Ok(json!({"echo": method, "seen": params}))
        }
    }

    #[tokio::test]
    async fn a_domain_method_is_dispatched_to_the_handler_and_keeps_the_link() {
        let handler = RecordingHandler {
            calls: Arc::new(Mutex::new(Vec::new())),
            fail_on: None,
        };
        let (mut client, _handle, task) =
            connect_handled(CountingSource::default(), handler, SERVER_CAPABILITIES).await;
        client
            .request(1, "catalog.search", json!({"query": "au"}))
            .await;
        let answered = response(client.read().await);
        assert!(answered.error.is_none());
        assert_eq!(answered.id, 1);
        let result = answered.result.as_ref().expect("resultado");
        assert_eq!(result.get("echo"), Some(&json!("catalog.search")));
        assert_eq!(
            result.get("seen").and_then(|seen| seen.get("query")),
            Some(&json!("au"))
        );
        client.request(2, methods::PING, json!({})).await;
        assert!(response(client.read().await).error.is_none());
        task.abort();
    }

    #[tokio::test]
    async fn a_domain_handler_error_forwards_code_message_and_keeps_the_link() {
        let handler = RecordingHandler {
            calls: Arc::new(Mutex::new(Vec::new())),
            fail_on: Some("auth.login".to_owned()),
        };
        let (mut client, _handle, task) =
            connect_handled(CountingSource::default(), handler, SERVER_CAPABILITIES).await;
        client.request(1, "auth.login", json!({"user": "u"})).await;
        let rejected = response(client.read().await);
        assert_eq!(
            rejected.error.as_ref().map(|error| error.code.as_str()),
            Some("domain_denied")
        );
        assert_eq!(
            rejected.error.as_ref().map(|error| error.message.as_str()),
            Some("bloqueado")
        );
        client.request(2, methods::PING, json!({})).await;
        assert!(response(client.read().await).error.is_none());
        task.abort();
    }

    #[tokio::test]
    async fn session_methods_bypass_the_domain_handler() {
        let handler = RecordingHandler {
            calls: Arc::new(Mutex::new(Vec::new())),
            fail_on: None,
        };
        let (mut client, _handle, task) =
            connect_handled(CountingSource::default(), handler, SERVER_CAPABILITIES).await;
        let opened = open(&mut client).await;
        assert!(opened.error.is_none());
        subscribe(&mut client, 2, &session_of(&opened), &["playback"]).await;
        task.abort();
    }
}
