use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context;
use serde_json::Value;
use talune_api::{
    Auth, Catalog, Config, LoginManager, SecretStore as ApiSecretStore, TokenSource, V1Client,
};
use talune_audio_interface::{
    DeviceInfo as AudioDevice, FallbackReason, Output as AudioOutput, OutputError as AudioError,
    OutputFactory as AudioFactory, OutputMode as AudioMode, PcmFormat,
};
use talune_audio_secret::{Secret, SecretStore as VaultSecretStore, SecretVault};
use talune_audio_sidecar::{
    channel, create_pipe, current_user_sid, decide, pipe_name_for_sid, serve, DefaultWatcher,
    DeviceAction, DeviceEvent, DeviceSelection, DomainError, DomainHandler, ServerOptions,
    SessionHandle, Snapshot, SnapshotError, SnapshotSource, WasapiFactory,
};
use talune_engine_dispatch::Dispatcher;
use talune_playback::resolver::TidalResolver;
use talune_playback::stream::StreamMode;
use talune_player::{
    AudioFormat, Fallback as PlayerFallback, Output as PlayerOutput, OutputError as PlayerError,
    OutputFactory as PlayerFactory, OutputMode as PlayerMode, Player,
};
use talune_protocol::{error_codes, payloads::DeviceInfo as ProtocolDevice};
use tokio::task::JoinHandle;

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

struct WasapiPort {
    factory: WasapiFactory,
}

struct WasapiOutputPort {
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

impl PlayerFactory for WasapiPort {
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
        Ok(Box::new(WasapiOutputPort { output }))
    }

    fn devices(&self) -> Result<Vec<ProtocolDevice>, PlayerError> {
        self.factory
            .devices()
            .map(|devices| devices.into_iter().map(to_protocol_device).collect())
            .map_err(to_player_error)
    }
}

impl PlayerOutput for WasapiOutputPort {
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

pub async fn run() -> anyhow::Result<()> {
    let vault =
        Arc::new(SecretVault::open().map_err(|_| anyhow::anyhow!("secret store unavailable"))?);
    let bridge: Arc<dyn ApiSecretStore> = Arc::new(VaultBridge {
        vault: vault.clone(),
    });
    let config = Config::from_env().context("carregar configuração")?;
    let auth = Auth::new(config.clone(), bridge.clone());
    let tokens = match auth.valid_tokens().await {
        Ok(tokens) => tokens,
        Err(_) => {
            eprintln!("taluned-win: sem sessao, iniciando deslogado; faca login no app");
            // Sem sessao e sem client confidencial: inicia deslogado.
            // Chamadas autenticadas falham com erro tipado ate o login via pipe.
            talune_api::StoredTokens {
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
            Box::new(WasapiPort {
                factory: WasapiFactory,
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
        .with_scrobble(bridge),
    );
    let options = server_options(&dispatcher);
    let sid = current_user_sid().context("descobrir SID do usuário")?;
    let name = pipe_name_for_sid(&sid);
    let mut server = create_pipe(&name, &sid, true).context("abrir named pipe")?;
    eprintln!("taluned-win ouvindo em {name}");
    spawn_default_watcher(player.clone());
    spawn_recents_observer(player.clone(), dispatcher.clone());
    let mut sessions: Vec<ActiveSession> = Vec::new();
    let mut watchdog = Watchdog::new();
    let mut tick = tokio::time::interval(WATCHDOG_TICK);
    loop {
        tokio::select! {
            connected = server.connect() => {
                connected.context("conectar pipe")?;
                let next = create_pipe(&name, &sid, false).context("criar named pipe")?;
                let active = std::mem::replace(&mut server, next);
                sessions.retain(|session| !session.handle.is_closed());
                sessions.push(spawn_session(active, player.clone(), dispatcher.clone(), options.clone()));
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

fn default_follow_action(
    mode: AudioMode,
    current_id: Option<&str>,
    default_id: Option<&str>,
    event: &DeviceEvent,
) -> bool {
    let selection = match (current_id, default_id) {
        (Some(current), Some(default)) if current != default => {
            DeviceSelection::Specific(current.to_string())
        }
        _ => DeviceSelection::Default,
    };
    decide(mode, &selection, event) == DeviceAction::ReopenDefault
}

fn spawn_default_watcher(player: Arc<Player>) {
    std::thread::spawn(move || {
        let (sender, events) = std::sync::mpsc::channel();
        let _watcher = match DefaultWatcher::watch(sender) {
            Ok(watcher) => watcher,
            Err(_) => return,
        };
        for event in events {
            let snapshot = player.snapshot();
            let mode = match snapshot.mode.as_deref() {
                Some("exclusive") => AudioMode::Exclusive,
                _ => AudioMode::Shared,
            };
            let default_id = player.devices().ok().and_then(|devices| {
                devices
                    .into_iter()
                    .find(|device| device.is_default)
                    .map(|device| device.id)
            });
            if default_follow_action(
                mode,
                snapshot.device_id.as_deref(),
                default_id.as_deref(),
                &event,
            ) {
                player.set_device(None);
            }
        }
    });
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
    pipe: tokio::net::windows::named_pipe::NamedPipeServer,
    player: Arc<Player>,
    dispatcher: Arc<Dispatcher>,
    options: ServerOptions,
) -> ActiveSession {
    let (handle, commands) = channel();
    spawn_bridge(&player, dispatcher.clone(), &handle);
    spawn_library_bridge(&dispatcher, &handle);
    let source = EngineSnapshot::new(dispatcher.clone());
    let port = DispatchPort::new(dispatcher);
    let task = tokio::spawn(serve(pipe, source, port, commands, options));
    ActiveSession { handle, task }
}

#[cfg(test)]
mod tests {
    use super::*;
    use talune_audio_sidecar::DeviceEvent;

    #[test]
    fn follows_the_system_default_on_change_and_removal() {
        let changed = DeviceEvent::DefaultChanged;
        assert!(default_follow_action(
            AudioMode::Shared,
            Some("caixa"),
            Some("caixa"),
            &changed
        ));
        assert!(default_follow_action(
            AudioMode::Shared,
            None,
            Some("caixa"),
            &changed
        ));
        assert!(!default_follow_action(
            AudioMode::Shared,
            Some("fones"),
            Some("caixa"),
            &changed
        ));
        assert!(!default_follow_action(
            AudioMode::Exclusive,
            Some("caixa"),
            Some("caixa"),
            &changed
        ));
    }

    #[test]
    fn only_the_lost_output_reopens_in_shared() {
        let gone = |id: &str| DeviceEvent::DeviceGone(id.to_string());
        assert!(default_follow_action(
            AudioMode::Shared,
            Some("fones"),
            Some("caixa"),
            &gone("fones")
        ));
        assert!(!default_follow_action(
            AudioMode::Shared,
            Some("fones"),
            Some("caixa"),
            &gone("caixa")
        ));
        assert!(!default_follow_action(
            AudioMode::Exclusive,
            Some("fones"),
            Some("caixa"),
            &gone("fones")
        ));
    }

    #[test]
    fn stays_idle_until_the_first_connection() {
        let mut watchdog = Watchdog::new();
        let start = Instant::now();

        assert_eq!(watchdog.on_tick(0, start), Decision::Continue);
        assert_eq!(
            watchdog.on_tick(0, start + WATCHDOG_GRACE + WATCHDOG_TICK),
            Decision::Continue
        );
    }

    #[test]
    fn keeps_running_while_a_session_is_open() {
        let mut watchdog = Watchdog::new();
        let start = Instant::now();
        watchdog.connected();

        let elapsed = WATCHDOG_GRACE + WATCHDOG_TICK;
        assert_eq!(watchdog.on_tick(1, start + elapsed), Decision::Continue);
        assert_eq!(watchdog.deadline, None);
    }

    #[test]
    fn exits_after_the_grace_without_sessions() {
        let mut watchdog = Watchdog::new();
        let start = Instant::now();
        watchdog.connected();

        assert_eq!(watchdog.on_tick(0, start), Decision::Continue);
        assert_eq!(
            watchdog.on_tick(0, start + WATCHDOG_GRACE / 2),
            Decision::Continue
        );
        assert_eq!(watchdog.on_tick(0, start + WATCHDOG_GRACE), Decision::Exit);
    }

    #[test]
    fn a_reconnection_resets_the_deadline() {
        let mut watchdog = Watchdog::new();
        let start = Instant::now();
        watchdog.connected();

        assert_eq!(watchdog.on_tick(0, start), Decision::Continue);
        watchdog.connected();
        assert_eq!(
            watchdog.on_tick(0, start + WATCHDOG_GRACE),
            Decision::Continue
        );
        assert_eq!(
            watchdog.on_tick(0, start + 2 * WATCHDOG_GRACE),
            Decision::Exit
        );
    }
}
