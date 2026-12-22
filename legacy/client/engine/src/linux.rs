use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context;
use serde_json::Value;
use talune_api::{
    Auth, Catalog, Config, LoginManager, SecretStore as ApiSecretStore, StoredTokens, TokenSource,
    V1Client,
};
use talune_audio_interface::{
    DeviceInfo as AudioDevice, FallbackReason, Output as AudioOutput, OutputError as AudioError,
    OutputFactory as AudioFactory, OutputMode as AudioMode, PcmFormat,
};
use talune_audio_linux::LinuxFactory;
use talune_audio_linux_secret::{Secret, SecretStore as VaultSecretStore, SecretVault};
use talune_audio_session::{
    channel, serve, DomainError, DomainHandler, ServerOptions, SessionHandle, Snapshot,
    SnapshotError, SnapshotSource,
};
use talune_engine_dispatch::Dispatcher;
use talune_playback::resolver::TidalResolver;
use talune_playback::stream::StreamMode;
use talune_player::{
    AudioFormat, Fallback as PlayerFallback, Output as PlayerOutput, OutputError as PlayerError,
    OutputFactory as PlayerFactory, OutputMode as PlayerMode, Player,
};
use talune_protocol::{error_codes, payloads::DeviceInfo as ProtocolDevice};
use tokio::net::{UnixListener, UnixStream};
use tokio::task::JoinHandle;

struct VaultBridge {
    vault: Arc<SecretVault>,
}

impl ApiSecretStore for VaultBridge {
    fn load(&self, account: &str) -> anyhow::Result<Option<String>> {
        let stored = self
            .vault
            .load(account)
            .map_err(|_| anyhow::anyhow!("secret store unavailable"))?;
        Ok(stored.map(|secret| secret.expose().to_owned()))
    }

    fn save(&self, account: &str, value: &str) -> anyhow::Result<()> {
        self.vault
            .save(account, &Secret::new(value))
            .map_err(|_| anyhow::anyhow!("secret store unavailable"))
    }

    fn clear(&self, account: &str) -> anyhow::Result<()> {
        self.vault
            .clear(account)
            .map_err(|_| anyhow::anyhow!("secret store unavailable"))
    }
}

pub struct EngineSnapshot {
    dispatcher: Arc<Dispatcher>,
}

impl EngineSnapshot {
    pub fn new(dispatcher: Arc<Dispatcher>) -> Self {
        Self { dispatcher }
    }
}

impl SnapshotSource for EngineSnapshot {
    fn snapshot(&self) -> Result<Snapshot, SnapshotError> {
        let view = self.dispatcher.snapshot();
        Ok(Snapshot::new(view.status, view.queue))
    }
}

pub struct DispatchPort {
    dispatcher: Arc<Dispatcher>,
}

impl DispatchPort {
    pub fn new(dispatcher: Arc<Dispatcher>) -> Self {
        Self { dispatcher }
    }
}

impl DomainHandler for DispatchPort {
    fn handle(&mut self, method: &str, params: &Value) -> Result<Value, DomainError> {
        let dispatcher = self.dispatcher.clone();
        let method = method.to_owned();
        let params = params.clone();
        tokio::task::block_in_place(move || {
            tokio::runtime::Handle::current().block_on(dispatcher.dispatch(&method, &params))
        })
        .map_err(|error| DomainError::new(error.code, error.message))
    }
}

pub fn server_options(dispatcher: &Dispatcher) -> ServerOptions {
    let mut options = ServerOptions::default();
    options.peer.name = "taluned-linux".to_owned();
    for capability in dispatcher.capabilities() {
        if !options
            .capabilities
            .iter()
            .any(|known| known == &capability)
        {
            options.capabilities.push(capability);
        }
    }
    options
}

struct LinuxPort {
    factory: LinuxFactory,
}

struct LinuxOutputPort {
    output: Box<dyn AudioOutput>,
}

fn to_pcm(format: AudioFormat) -> PcmFormat {
    PcmFormat {
        sample_rate: format.sample_rate,
        channels: format.channels,
        bits: format.bits,
        valid_bits: format.valid_bits,
    }
}

fn to_audio_format(format: PcmFormat) -> AudioFormat {
    AudioFormat {
        sample_rate: format.sample_rate,
        channels: format.channels,
        bits: format.bits,
        valid_bits: format.valid_bits,
    }
}

fn to_audio_mode(mode: PlayerMode) -> AudioMode {
    match mode {
        PlayerMode::Exclusive => AudioMode::Exclusive,
        PlayerMode::Shared => AudioMode::Shared,
    }
}

fn to_player_mode(mode: AudioMode) -> PlayerMode {
    match mode {
        AudioMode::Exclusive => PlayerMode::Exclusive,
        AudioMode::Shared => PlayerMode::Shared,
    }
}

fn to_player_error(error: AudioError) -> PlayerError {
    match error {
        AudioError::Disconnected(message) => PlayerError::Disconnected(message),
        AudioError::Busy(message) => PlayerError::Busy(message),
        AudioError::NotFound(message) => PlayerError::NotFound(message),
        AudioError::FormatUnsupported(message) => PlayerError::FormatUnsupported(message),
        AudioError::Other(message) => PlayerError::Other(message),
    }
}

fn to_player_fallback_code(reason: FallbackReason) -> &'static str {
    match reason {
        FallbackReason::DeviceNotFound => error_codes::DEVICE_NOT_FOUND,
        FallbackReason::DeviceBusy => error_codes::DEVICE_BUSY,
        FallbackReason::FormatUnsupported => error_codes::FORMAT_UNSUPPORTED,
    }
}

fn to_protocol_device(device: AudioDevice) -> ProtocolDevice {
    ProtocolDevice {
        id: device.id,
        name: device.name,
        is_default: device.is_default,
    }
}

impl PlayerFactory for LinuxPort {
    fn open(
        &mut self,
        format: AudioFormat,
        device: Option<&str>,
        mode: PlayerMode,
    ) -> Result<Box<dyn PlayerOutput>, PlayerError> {
        let output = self
            .factory
            .open(to_pcm(format), device, to_audio_mode(mode))
            .map_err(to_player_error)?;
        Ok(Box::new(LinuxOutputPort { output }))
    }

    fn devices(&self) -> Result<Vec<ProtocolDevice>, PlayerError> {
        self.factory
            .devices()
            .map(|devices| devices.into_iter().map(to_protocol_device).collect())
            .map_err(to_player_error)
    }
}

impl PlayerOutput for LinuxOutputPort {
    fn format(&self) -> AudioFormat {
        to_audio_format(self.output.format())
    }

    fn mode(&self) -> PlayerMode {
        to_player_mode(self.output.mode())
    }

    fn bit_perfect(&self) -> bool {
        self.output.bit_perfect()
    }

    fn device_id(&self) -> Option<String> {
        self.output.device_id()
    }

    fn device_name(&self) -> Option<String> {
        self.output.device_name()
    }

    fn fallback(&self) -> Option<PlayerFallback> {
        self.output.fallback().map(|fallback| PlayerFallback {
            code: to_player_fallback_code(fallback.reason),
            message: fallback.message,
        })
    }

    fn write(&mut self, pcm: &[u8]) -> Result<usize, PlayerError> {
        self.output.write(pcm).map_err(to_player_error)
    }

    fn flush(&mut self) -> Result<(), PlayerError> {
        self.output.flush().map_err(to_player_error)
    }

    fn played_frames(&self) -> u64 {
        self.output.played_frames()
    }

    fn pause(&mut self) -> Result<(), PlayerError> {
        self.output.pause().map_err(to_player_error)
    }

    fn resume(&mut self) -> Result<(), PlayerError> {
        self.output.resume().map_err(to_player_error)
    }

    fn drain(&mut self) {
        self.output.drain();
    }
}

struct ActiveSession {
    handle: SessionHandle,
    task: JoinHandle<std::io::Result<()>>,
}

const WATCHDOG_TICK: Duration = Duration::from_millis(250);
const WATCHDOG_GRACE: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Decision {
    Continue,
    Exit,
}

struct Watchdog {
    armed: bool,
    deadline: Option<Instant>,
}

impl Watchdog {
    const fn new() -> Self {
        Self {
            armed: false,
            deadline: None,
        }
    }

    fn connected(&mut self) {
        self.armed = true;
        self.deadline = None;
    }

    fn on_tick(&mut self, sessions: usize, now: Instant) -> Decision {
        if !self.armed || sessions > 0 {
            self.deadline = None;
            return Decision::Continue;
        }
        match self.deadline {
            Some(deadline) if now >= deadline => Decision::Exit,
            Some(_) => Decision::Continue,
            None => {
                self.deadline = Some(now + WATCHDOG_GRACE);
                Decision::Continue
            }
        }
    }
}

fn socket_path_in(directory: &Path, uid: u32) -> PathBuf {
    directory.join(format!("talune-{uid}.sock"))
}

fn socket_path() -> anyhow::Result<PathBuf> {
    let directory = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .context("XDG_RUNTIME_DIR ausente")?;
    // SAFETY: getuid não recebe ponteiros e não falha.
    Ok(socket_path_in(&directory, unsafe { libc::getuid() }))
}

pub async fn run() -> anyhow::Result<()> {
    let vault =
        Arc::new(SecretVault::open().map_err(|_| anyhow::anyhow!("secret store unavailable"))?);
    let store: Arc<dyn ApiSecretStore> = Arc::new(VaultBridge {
        vault: vault.clone(),
    });
    let config = Config::from_env().context("carregar configuração")?;
    let auth = Auth::new(config.clone(), store.clone());
    let tokens = match auth.valid_tokens().await {
        Ok(tokens) => tokens,
        Err(_) => {
            eprintln!("taluned: sem sessao, iniciando deslogado; faca login no app");
            StoredTokens {
                access_token: String::new(),
                refresh_token: None,
                expires_at: 0,
                token_type: String::from("Bearer"),
                scope: None,
                client_id: config.client_id.clone(),
                client_unique_key: None,
            }
        }
    };
    let source: Arc<dyn TokenSource> = Arc::new(auth.clone());
    let client =
        V1Client::new(tokens.access_token, config.country.clone()).with_token_source(source);
    let resolver =
        Arc::new(TidalResolver::new(client.clone(), false).with_mode(StreamMode::Streaming));
    let player = Arc::new(
        Player::new(
            Box::new(LinuxPort {
                factory: LinuxFactory,
            }),
            resolver,
            tokio::runtime::Handle::current(),
        )
        .context("iniciar player")?,
    );
    let dispatcher = Arc::new(
        crate::media::equip(
            Dispatcher::new(player.clone())
                .with_login(LoginManager::new(auth.clone()))
                .with_catalog(Catalog::new(auth))
                .with_session_api(client),
        )
        .with_scrobble(store),
    );
    let options = server_options(&dispatcher);
    let path = socket_path()?;
    if path.exists() {
        match std::os::unix::net::UnixStream::connect(&path) {
            Ok(_) => anyhow::bail!("já existe um engine ouvindo em {}", path.display()),
            Err(_) => {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
    let listener = UnixListener::bind(&path).context("abrir Unix socket")?;
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
        .context("restringir Unix socket")?;
    eprintln!("taluned ouvindo em {}", path.display());
    spawn_recents_observer(player.clone(), dispatcher.clone());
    let mut sessions: Vec<ActiveSession> = Vec::new();
    let mut watchdog = Watchdog::new();
    let mut tick = tokio::time::interval(WATCHDOG_TICK);
    loop {
        tokio::select! {
            accepted = listener.accept() => {
                let (stream, _) = accepted.context("aceitar Unix socket")?;
                sessions.retain(|session| !session.handle.is_closed());
                sessions.push(spawn_session(stream, player.clone(), dispatcher.clone(), options.clone()));
                watchdog.connected();
            }
            _ = tick.tick() => {
                sessions.retain(|session| !session.handle.is_closed());
                if watchdog.on_tick(sessions.len(), Instant::now()) == Decision::Exit {
                    break;
                }
            }
            _ = tokio::signal::ctrl_c() => {
                break;
            }
        }
    }
    player.stop();
    for session in &sessions {
        session.handle.shutdown("server_stopping", true);
    }
    for session in sessions {
        let _ = session.task.await;
    }
    let _ = std::fs::remove_file(&path);
    Ok(())
}

fn event_params(
    dispatcher: &Dispatcher,
    event: &talune_player::PlayerEvent,
) -> Option<(String, serde_json::Value)> {
    dispatcher
        .wire_event(event)
        .ok()
        .map(|wire| (wire.method, wire.params))
}

fn spawn_bridge(player: &Player, dispatcher: Arc<Dispatcher>, handle: &SessionHandle) {
    let mut events = player.subscribe();
    let handle = handle.clone();
    tokio::spawn(async move {
        loop {
            let event = match events.recv().await {
                Ok(event) => event,
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
            };
            let allowed = matches!(
                event,
                talune_player::PlayerEvent::State(_)
                    | talune_player::PlayerEvent::TrackStarted(_)
                    | talune_player::PlayerEvent::TrackEnded(_)
                    | talune_player::PlayerEvent::Position(_)
                    | talune_player::PlayerEvent::QueueChanged(_)
                    | talune_player::PlayerEvent::OutputFallback(_)
                    | talune_player::PlayerEvent::DeviceLost(_)
                    | talune_player::PlayerEvent::DeviceRecovered(_)
                    | talune_player::PlayerEvent::Error(_)
            );
            if !allowed {
                continue;
            }
            let Some((method, params)) = event_params(&dispatcher, &event) else {
                continue;
            };
            if !handle.emit(method, params) {
                break;
            }
        }
    });
}

fn spawn_recents_observer(player: Arc<Player>, dispatcher: Arc<Dispatcher>) {
    let mut events = player.subscribe();
    tokio::spawn(async move {
        loop {
            let event = match events.recv().await {
                Ok(event) => event,
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
            };
            if !matches!(
                event,
                talune_player::PlayerEvent::TrackStarted(_)
                    | talune_player::PlayerEvent::TrackEnded(_)
            ) {
                continue;
            }
            let dispatcher = dispatcher.clone();
            let _ =
                tokio::task::spawn_blocking(move || dispatcher.observe_player_event(&event)).await;
        }
    });
}

fn spawn_library_bridge(dispatcher: &Dispatcher, handle: &SessionHandle) {
    let mut events = dispatcher.subscribe_events();
    let handle = handle.clone();
    tokio::spawn(async move {
        loop {
            match events.recv().await {
                Ok(event) => {
                    if !handle.emit(event.method, event.params) {
                        break;
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
            }
        }
    });
}

fn spawn_session(
    stream: UnixStream,
    player: Arc<Player>,
    dispatcher: Arc<Dispatcher>,
    options: ServerOptions,
) -> ActiveSession {
    let (handle, commands) = channel();
    spawn_bridge(&player, dispatcher.clone(), &handle);
    spawn_library_bridge(&dispatcher, &handle);
    let source = EngineSnapshot::new(dispatcher.clone());
    let port = DispatchPort::new(dispatcher);
    let task = tokio::spawn(serve(stream, source, port, commands, options));
    ActiveSession { handle, task }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_is_per_user_and_uses_the_runtime_dir() {
        let path = socket_path_in(Path::new("/run/user/1000"), 1000);
        assert_eq!(path, PathBuf::from("/run/user/1000/talune-1000.sock"));
    }

    #[test]
    fn watchdog_exits_after_the_grace_without_sessions() {
        let mut watchdog = Watchdog::new();
        let start = Instant::now();
        assert_eq!(watchdog.on_tick(0, start), Decision::Continue);
        watchdog.connected();
        assert_eq!(watchdog.on_tick(0, start), Decision::Continue);
        assert_eq!(
            watchdog.on_tick(0, start + WATCHDOG_GRACE + WATCHDOG_TICK),
            Decision::Exit
        );
    }

    #[test]
    fn watchdog_stays_alive_while_a_session_is_open() {
        let mut watchdog = Watchdog::new();
        let start = Instant::now();
        watchdog.connected();
        assert_eq!(
            watchdog.on_tick(1, start + WATCHDOG_GRACE + WATCHDOG_TICK),
            Decision::Continue
        );
        assert_eq!(watchdog.deadline, None);
    }
}
