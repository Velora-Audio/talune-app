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

/// Qualidade pedida compartilhada com a UI: a pílula de qualidade e as
/// configurações trocam o valor e o resolver lê o novo na próxima faixa.
pub type QualityShared = Arc<std::sync::Mutex<model::AudioQuality>>;

/// A qualidade REAL que tocou, com o id da faixa: o resolver anota
/// `(track.id, tier)` a cada sucesso (visível no downgrade silencioso) e
/// a shell adota no `Started` quando o id bate.
pub type ActualQualityShared = Arc<std::sync::Mutex<Option<(u64, model::AudioQuality)>>>;

pub fn audio_quality_of(setting: &str) -> model::AudioQuality {
    match setting {
        "low" => model::AudioQuality::Low,
        "high" => model::AudioQuality::High,
        "hi_res" => model::AudioQuality::HiResLossless,
        _ => model::AudioQuality::Lossless,
    }
}

pub struct TidalResolver {
    api: Arc<TidalApi>,
    quality: QualityShared,
    actual: ActualQualityShared,
}

impl Resolver for TidalResolver {
    fn resolve(&self, track: &EngineTrack) -> Result<ManifestSpec, FetchError> {
        let quality = match self.quality.lock() {
            Ok(q) => *q,
            Err(poison) => *poison.into_inner(),
        };
        // A mais próxima da pedida: se o tier recusar, desce um degrau
        // em vez de falhar a faixa (429/5xx/DRM param na hora).
        let escada: &[model::AudioQuality] = match quality {
            model::AudioQuality::HiResLossless => &[
                model::AudioQuality::HiResLossless,
                model::AudioQuality::Lossless,
                model::AudioQuality::High,
                model::AudioQuality::Low,
            ],
            model::AudioQuality::Lossless => &[
                model::AudioQuality::Lossless,
                model::AudioQuality::High,
                model::AudioQuality::Low,
            ],
            model::AudioQuality::High => &[model::AudioQuality::High, model::AudioQuality::Low],
            model::AudioQuality::Low => &[model::AudioQuality::Low],
        };
        let mut ultimo: Option<ApiError> = None;
        for tier in escada {
            let info = runtime::runtime()
                .block_on(self.api.playback_info(model::TrackId(track.id), *tier));
            match info {
                Ok(info) => {
                    let mut gravado = match self.actual.lock() {
                        Ok(g) => g,
                        Err(envenenado) => envenenado.into_inner(),
                    };
                    *gravado = Some((track.id, *tier));
                    if *tier != quality {
                        log::info!(
                            target: "talune_app::perf",
                            "qualidade pedida {quality:?} indisponivel; tocando a mais proxima: {tier:?}"
                        );
                    }
                    return Ok(match &info.source {
                        model::ManifestSource::Bts { url } => ManifestSpec::HttpFile {
                            url: url.clone(),
                            container: container_of(&info.codec),
                        },
                        model::ManifestSource::Dash(xml) => ManifestSpec::Dash { mpd: xml.clone() },
                    });
                }
                Err(ApiError::RateLimited(_)) | Err(ApiError::Status { status: 429, .. }) => {
                    return Err(FetchError::RateLimited(None));
                }
                Err(ApiError::Status { status, .. }) if (500..600).contains(&status) => {
                    return Err(FetchError::Transient);
                }
                Err(ApiError::StreamProtected) => {
                    return Err(FetchError::Permanent("stream protegido (DRM)".into()));
                }
                Err(error) => ultimo = Some(error),
            }
        }
        Err(FetchError::Permanent(format!(
            "{}",
            ultimo.expect("escada nao vazia")
        )))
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

/// A fábrica de saída do motor, por plataforma: no Linux o ALSA com o
/// dispositivo escolhido (`default` ou `hw:`); no Windows o WASAPI com o
/// id pedido (`"default"` = padrão do sistema); no macOS o backend
/// compartilhado da plataforma (`device_id` sem uso).
#[cfg(target_os = "linux")]
fn output_factory(device_id: &str) -> Box<dyn audio_out::OutputFactory> {
    let device = if device_id == "default" {
        audio_out::DeviceChoice::Default
    } else {
        audio_out::DeviceChoice::Hw(device_id.to_string())
    };
    Box::new(audio_out::AlsaFactory {
        device,
        options: audio_out::OutputOptions::default(),
    })
}

#[cfg(target_os = "windows")]
fn output_factory(device_id: &str) -> Box<dyn audio_out::OutputFactory> {
    let pedido = if device_id == "default" {
        None
    } else {
        Some(device_id.to_string())
    };
    Box::new(audio_out::WasapiFactory { device_id: pedido })
}

#[cfg(target_os = "macos")]
fn output_factory(device_id: &str) -> Box<dyn audio_out::OutputFactory> {
    let _ = device_id;
    Box::new(audio_out::CoreAudioFactory)
}

/// Sobe o motor persistente da sessão: eventos vão para `tx` (a shell
/// os bombeia para o estado dela) e o crossfade/gapless das settings já
/// entram aplicados. Devolve o handle, a qualidade pedida compartilhada e
/// a qualidade real compartilhada.
pub fn start_persistent_engine(
    api: Arc<TidalApi>,
    quality_setting: &str,
    crossfade_secs: u8,
    device_id: &str,
    tx: async_channel::Sender<Event>,
) -> (
    talune_engine::EngineHandle,
    QualityShared,
    ActualQualityShared,
) {
    let quality = Arc::new(std::sync::Mutex::new(audio_quality_of(quality_setting)));
    let actual: ActualQualityShared = Arc::new(std::sync::Mutex::new(None));
    let handle = start_engine(
        output_factory(device_id),
        Arc::new(TidalFetch { api: api.clone() }),
        Arc::new(TidalResolver {
            api,
            quality: quality.clone(),
            actual: actual.clone(),
        }),
        Box::new(move |event| {
            let _ = tx.try_send(event);
        }),
        None,
    );
    handle.send(Command::SetGapless(true));
    if crossfade_secs > 0 {
        handle.send(Command::SetCrossfade(f32::from(crossfade_secs)));
    }
    (handle, quality, actual)
}

/// Toca uma faixa real pelo ALSA/PipeWire e espera `seconds` segundos
/// (ou até a faixa acabar). Devolve `true` se ouviu `Playing`.
pub fn play_track(api: Arc<TidalApi>, track_id: u64, seconds: u64) -> bool {
    let (tx, rx) = async_channel::bounded::<Event>(64);
    let (handle, _quality, _actual) = start_persistent_engine(api, "lossless", 0, "default", tx);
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

    /// A fábrica escolhida é a do backend da plataforma em execução.
    #[test]
    fn output_factory_matches_platform() {
        let factory = output_factory("default");
        #[cfg(target_os = "linux")]
        assert_eq!(audio_out::OutputFactory::name(&*factory), "alsa");
        #[cfg(target_os = "windows")]
        assert_eq!(audio_out::OutputFactory::name(&*factory), "wasapi");
        #[cfg(target_os = "macos")]
        assert_eq!(audio_out::OutputFactory::name(&*factory), "coreaudio");
    }

    #[test]
    fn container_maps_codecs() {
        use talune_engine::decode::Container;
        assert_eq!(container_of("FLAC"), Container::Flac);
        assert_eq!(container_of("AAC LC mp4"), Container::Mp4);
    }

    /// O resolver anota a qualidade REAL na hora do downgrade: pedido
    /// Lossless, primeiro tier recusado, segundo (High) responde — o
    /// compartilhado guarda `(track.id, High)`, não o pedido.
    #[test]
    fn resolver_records_actual_tier_when_downgrading() {
        use talune_tidal::test_server::{ScriptedResponse, TestServer};

        const TRACK: u64 = 77_646_168;
        const PATH: &str = "/v1/tracks/77646168/playbackinfopostpaywall";
        // BTS Lossless com o `manifest` em base64 (o `manifestMimeType`
        // pede string; o DTO decodifica para o JSON interno).
        let bts = "eyJtaW1lVHlwZSI6ImF1ZGlvL2ZsYWMiLCJjb2RlY3MiOiJmbGFjIiwiZW5jcnlwdGlvblR5cGUiOiJOT05FIiwidXJscyI6WyJodHRwczovL2F1ZGlvLnRpZGFsLmNvbS8wLmZsYWM/dG9rZW49dCJdfQ==";
        let corpo = format!(
            r#"{{"trackId":{TRACK},"assetPresentation":"FULL","audioQuality":"LOSSLESS","manifestMimeType":"application/vnd.tidal.bts","manifest":"{bts}"}}"#
        );
        // Só a subida do servidor roda no runtime (o `resolve` bloqueia
        // nele por dentro; aninhar `block_on` aborta o teste).
        let server = runtime::runtime().block_on(TestServer::start());
        {
            // Primeiro tier (Lossless) recusado com 403: a rota OpenAPI
            // (sem registro → 404) também recusa, a escada desce para o
            // High e o BTS responde. (Um corpo 200 ilegível não serve: o
            // `get_json` retenta decode falho como resposta cortada.)
            server.on(
                "GET",
                PATH,
                ScriptedResponse::json(
                    403,
                    r#"{"status":403,"subStatus":4033,"userMessage":"Subscription does not include this"}"#,
                ),
            );
            server.on("GET", PATH, ScriptedResponse::json(200, &corpo));

            let http = talune_tidal::http::build_client(&talune_tidal::http::HttpConfig {
                proxy: talune_tidal::http::ProxyConfig::Off,
                user_agent: "TaluneGPUI-test/0.1".into(),
            })
            .expect("cliente http");
            let base = server.base_url();
            let ep = talune_tidal::config::Endpoints {
                auth: format!("{base}/oauth2"),
                v1: format!("{base}/v1"),
                v2: format!("{base}/v2"),
                openapi: format!("{base}/v2"),
                ec: format!("{base}/ec"),
            };
            let grant = talune_tidal::auth::TidalGrant {
                flow: talune_tidal::config::Flow::Device,
                client_id: "dev-client".into(),
                client_secret: String::new(),
                access_token: "tok".into(),
                refresh_token: "ref".into(),
                expires_at: u64::MAX,
                user_id: 1,
                country_code: "BR".into(),
                client_unique_key: String::new(),
                scope: String::new(),
            };
            let persist: talune_tidal::tokens::PersistGrant = Arc::new(|_| {});
            let tokens =
                talune_tidal::tokens::Tokens::new(grant, http.clone(), ep.clone(), persist);
            let api = Arc::new(talune_tidal::api::TidalApi::new(http, ep, tokens));

            let quality = Arc::new(std::sync::Mutex::new(model::AudioQuality::Lossless));
            let actual: ActualQualityShared = Arc::new(std::sync::Mutex::new(None));
            let resolver = TidalResolver {
                api,
                quality,
                actual: actual.clone(),
            };
            let track = EngineTrack {
                id: TRACK,
                title: String::new(),
                artist: String::new(),
                duration_secs: 0,
                isrc: None,
                artist_ids: Vec::new(),
            };
            let spec = talune_engine::Resolver::resolve(&resolver, &track);
            let spec = spec.expect("o tier High responde");
            assert!(
                matches!(spec, talune_engine::ManifestSpec::HttpFile { .. }),
                "BTS vira arquivo HTTP: {spec:?}"
            );
            assert_eq!(
                *actual.lock().expect("actual"),
                Some((TRACK, model::AudioQuality::High)),
                "o tier que respondeu, não o pedido"
            );
            // A escada tentou o pedido primeiro, tentou o OpenAPI e
            // desceu um degrau até o High responder.
            let caminhos: Vec<String> = server.requests().into_iter().map(|r| r.path).collect();
            assert_eq!(caminhos.len(), 3, "{caminhos:?}");
            assert!(
                caminhos[0].contains("audioquality=LOSSLESS"),
                "{caminhos:?}"
            );
            assert!(caminhos[1].contains("trackManifests"), "{caminhos:?}");
            assert!(caminhos[2].contains("audioquality=HIGH"), "{caminhos:?}");
        }
    }
}
