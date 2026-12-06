use std::sync::Arc;

use anyhow::Context;
use serde_json::Value;
use talune_api::{
    secret::default_store, Auth, Catalog, Config, LoginManager, StoredTokens, TokenSource, V1Client,
};
use talune_audio_apple::CoreAudioFactory;
use talune_audio_interface::{
    DeviceInfo as AudioDevice, FallbackReason, Output as AudioOutput, OutputError as AudioError,
    OutputFactory as AudioFactory, OutputMode as AudioMode, PcmFormat,
};
use talune_engine_dispatch::{Dispatcher, ProtocolError};
use talune_playback::resolver::TidalResolver;
use talune_playback::stream::StreamMode;
use talune_player::{
    AudioFormat, Fallback as PlayerFallback, Output as PlayerOutput, OutputError as PlayerError,
    OutputFactory as PlayerFactory, OutputMode as PlayerMode, Player, Resolver,
};
use talune_protocol::{error_codes, payloads::DeviceInfo as ProtocolDevice};

pub struct MacEngine {
    player: Arc<Player>,
    dispatcher: Arc<Dispatcher>,
}

impl MacEngine {
    pub fn with_factory(
        factory: Box<dyn PlayerFactory>,
        resolver: Arc<dyn Resolver>,
    ) -> std::io::Result<Self> {
        let player = Arc::new(Player::new(
            factory,
            resolver,
            tokio::runtime::Handle::current(),
        )?);
        let dispatcher = Arc::new(Dispatcher::new(player.clone()));
        Ok(Self { player, dispatcher })
    }

    pub async fn start() -> anyhow::Result<Self> {
        let store = default_store();
        let config = Config::from_env().context("carregar configuração")?;
        let auth = Auth::new(config.clone(), store.clone());
        let tokens = match auth.valid_tokens().await {
            Ok(tokens) => tokens,
            Err(_) => {
                eprintln!("talune-client: sem sessao, iniciando deslogado; faca login no app");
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
                Box::new(CoreAudioPort {
                    factory: CoreAudioFactory,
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
        Ok(Self { player, dispatcher })
    }

    pub fn player(&self) -> &Arc<Player> {
        &self.player
    }

    pub fn dispatcher(&self) -> &Arc<Dispatcher> {
        &self.dispatcher
    }

    pub async fn dispatch(&self, method: &str, params: &Value) -> Result<Value, ProtocolError> {
        self.dispatcher.dispatch(method, params).await
    }

    pub fn capabilities(&self) -> Vec<String> {
        self.dispatcher.capabilities()
    }
}

struct CoreAudioPort {
    factory: CoreAudioFactory,
}

struct CoreAudioOutputPort {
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

impl PlayerFactory for CoreAudioPort {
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
        Ok(Box::new(CoreAudioOutputPort { output }))
    }

    fn devices(&self) -> Result<Vec<ProtocolDevice>, PlayerError> {
        self.factory
            .devices()
            .map(|devices| devices.into_iter().map(to_protocol_device).collect())
            .map_err(to_player_error)
    }
}

impl PlayerOutput for CoreAudioOutputPort {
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
