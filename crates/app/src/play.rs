//! Ponte TIDAL → engine: `Fetch`/`Resolver` sobre a `TidalApi` e o
//! comando `--play <track_id>` (o smoke da Fase P, como o F2 do molde).

use std::sync::Arc;
use std::time::Duration;

use talune_engine::{
    Command, Event, Fetch, FetchError, ManifestSpec, Resolver, Start, Track as EngineTrack,
    start_engine,
};
use talune_model as model;
use talune_tidal::api::TidalApi;
use talune_tidal::error::ApiError;

use crate::runtime;

pub struct TidalFetch {
    api: Arc<TidalApi>,
}

impl Fetch for TidalFetch {
    fn get_bytes(&self, url: &str) -> Result<Vec<u8>, FetchError> {
        match runtime::runtime().block_on(self.api.get_bytes(url)) {
            Ok(bytes) => Ok(bytes),
            Err(ApiError::RateLimited(_)) | Err(ApiError::Status { status: 429, .. }) => {
                Err(FetchError::RateLimited(None))
            }
            Err(ApiError::Status { status, .. }) if (500..600).contains(&status) => {
                Err(FetchError::Transient)
            }
            Err(_) => Err(FetchError::Permanent("stream recusado".into())),
        }
    }
}

pub struct TidalResolver {
    api: Arc<TidalApi>,
}

impl Resolver for TidalResolver {
    fn resolve(&self, track: &EngineTrack) -> Result<ManifestSpec, FetchError> {
        let info = runtime::runtime().block_on(
            self.api
                .playback_info(model::TrackId(track.id), model::AudioQuality::Lossless),
        );
        match info {
            Ok(info) => Ok(match &info.source {
                model::ManifestSource::Bts { url } => ManifestSpec::HttpFile {
                    url: url.clone(),
                    container: container_of(&info.codec),
                },
                model::ManifestSource::Dash(xml) => ManifestSpec::Dash { mpd: xml.clone() },
            }),
            Err(ApiError::RateLimited(_)) | Err(ApiError::Status { status: 429, .. }) => {
                Err(FetchError::RateLimited(None))
            }
            Err(ApiError::Status { status, .. }) if (500..600).contains(&status) => {
                Err(FetchError::Transient)
            }
            Err(error) => Err(FetchError::Permanent(format!("{error}"))),
        }
    }
}

fn container_of(codec: &str) -> talune_engine::decode::Container {
    use talune_engine::decode::Container;
    match codec.to_ascii_lowercase().as_str() {
        c if c.contains("flac") => Container::Flac,
        c if c.contains("mp4") || c.contains("aac") => Container::Mp4,
        _ => Container::Flac,
    }
}

/// Toca uma faixa real pelo ALSA/PipeWire e espera `seconds` segundos
/// (ou até a faixa acabar). Devolve `true` se ouviu `Playing`.
pub fn play_track(api: Arc<TidalApi>, track_id: u64, seconds: u64) -> bool {
    let (tx, rx) = async_channel::bounded::<Event>(64);
    let handle = start_engine(
        Box::new(audio_out::AlsaFactory {
            device: audio_out::DeviceChoice::Default,
            options: audio_out::OutputOptions::default(),
        }),
        Arc::new(TidalFetch { api: api.clone() }),
        Arc::new(TidalResolver { api }),
        Box::new(move |event| {
            let _ = tx.try_send(event);
        }),
        None,
    );
    handle.send(Command::Load {
        context_uri: "talune://play".into(),
        tracks: vec![EngineTrack {
            id: track_id,
            title: String::new(),
            artist: String::new(),
            duration_secs: 0,
            isrc: None,
            artist_ids: Vec::new(),
        }],
        start: Start::Index(0),
    });
    let deadline = std::time::Instant::now() + Duration::from_secs(seconds);
    let mut heard_playing = false;
    while std::time::Instant::now() < deadline {
        match rx.recv_blocking() {
            Ok(Event::Started { .. }) => heard_playing = true,
            Ok(Event::Finished { .. } | Event::QueueEnded) | Err(_) => break,
            Ok(_) => {}
        }
    }
    handle.send(Command::Stop);
    heard_playing
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn container_maps_codecs() {
        use talune_engine::decode::Container;
        assert_eq!(container_of("FLAC"), Container::Flac);
        assert_eq!(container_of("AAC LC mp4"), Container::Mp4);
    }
}
