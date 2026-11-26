use std::ffi::CString;
use std::sync::atomic::{AtomicU64, Ordering};

use alsa::card::{Card, Iter as CardIter};
use alsa::pcm::{Access, Format, HwParams, State, PCM};
use alsa::{Direction, ValueOr};
use talune_audio_interface::{
    DeviceInfo, Fallback, FallbackReason, Output, OutputError, OutputFactory, OutputMode, PcmFormat,
};

pub const DEFAULT_DEVICE: &str = "default";
pub const DEFAULT_DEVICE_NAME: &str = "Padrão do sistema (PipeWire/WirePlumber)";

const PERIOD_FRAMES: alsa::pcm::Frames = 1024;
const BUFFER_FRAMES: alsa::pcm::Frames = 4096;

fn output_error(context: &str, error: alsa::Error) -> OutputError {
    let message = format!("{context}: {error}");
    match error.errno() {
        libc::EBUSY => OutputError::Busy(message),
        libc::ENOENT | libc::ENODEV | libc::ENXIO => OutputError::NotFound(message),
        libc::EINVAL | libc::ENOTSUP => OutputError::FormatUnsupported(message),
        libc::EPIPE | libc::ESTRPIPE => OutputError::Disconnected(message),
        _ => OutputError::Other(message),
    }
}

fn alsa_format(format: PcmFormat) -> Option<Format> {
    match (format.bits, format.valid_bits) {
        (16, 16) => Some(Format::s16()),
        (24, 24) => Some(Format::s24_3()),
        (32, 24) => Some(Format::s24()),
        (32, 32) => Some(Format::s32()),
        _ => None,
    }
}

fn bytes_per_frame(format: PcmFormat) -> Option<usize> {
    let bytes = usize::from(format.channels) * usize::from(format.bits) / 8;
    (bytes > 0).then_some(bytes)
}

fn device_id(index: i32) -> String {
    format!("hw:{index}")
}

fn device_name(card: Card) -> String {
    card.get_longname()
        .or_else(|_| card.get_name())
        .unwrap_or_else(|_| format!("Placa ALSA {}", card.get_index()))
}

fn default_card() -> Option<(String, String)> {
    CardIter::new()
        .filter_map(Result::ok)
        .next()
        .map(|card| (device_id(card.get_index()), device_name(card)))
}

fn direct_device(device: Option<&str>) -> Option<(String, String)> {
    match device {
        Some(id) if id != DEFAULT_DEVICE => {
            let card = id
                .strip_prefix("hw:")
                .and_then(|raw| raw.parse::<i32>().ok());
            let name = card
                .map(|index| device_name(Card::new(index)))
                .unwrap_or_else(|| id.to_owned());
            Some((id.to_owned(), name))
        }
        _ => default_card(),
    }
}

fn configure(pcm: &PCM, format: PcmFormat, bit_perfect: bool) -> Result<(), OutputError> {
    let alsa_format = alsa_format(format)
        .ok_or_else(|| OutputError::FormatUnsupported("formato PCM sem mapa ALSA".to_string()))?;
    let hwp = HwParams::any(pcm).map_err(|error| output_error("hw_params", error))?;
    hwp.set_access(Access::RWInterleaved)
        .map_err(|error| output_error("access", error))?;
    hwp.set_format(alsa_format)
        .map_err(|error| output_error("format", error))?;
    hwp.set_rate(format.sample_rate, ValueOr::Nearest)
        .map_err(|error| output_error("rate", error))?;
    hwp.set_channels(u32::from(format.channels))
        .map_err(|error| output_error("channels", error))?;
    hwp.set_period_size_near(PERIOD_FRAMES, ValueOr::Nearest)
        .map_err(|error| output_error("period", error))?;
    hwp.set_buffer_size_near(BUFFER_FRAMES)
        .map_err(|error| output_error("buffer", error))?;
    pcm.hw_params(&hwp)
        .map_err(|error| output_error("hw_params apply", error))?;

    if bit_perfect && hwp.get_rate().ok() != Some(format.sample_rate) {
        return Err(OutputError::FormatUnsupported(
            "taxa escolhida diferente da decodificada".to_string(),
        ));
    }

    let swp = pcm
        .sw_params_current()
        .map_err(|error| output_error("sw_params", error))?;
    let buffer = hwp
        .get_buffer_size()
        .map_err(|error| output_error("buffer size", error))?;
    swp.set_start_threshold(buffer)
        .map_err(|error| output_error("start threshold", error))?;
    swp.set_avail_min(PERIOD_FRAMES / 2)
        .map_err(|error| output_error("avail min", error))?;
    pcm.sw_params(&swp)
        .map_err(|error| output_error("sw_params apply", error))?;
    Ok(())
}

pub struct LinuxOutput {
    pcm: PCM,
    format: PcmFormat,
    mode: OutputMode,
    bit_perfect: bool,
    device_id: String,
    device_name: String,
    fallback: Option<Fallback>,
    bytes_per_frame: usize,
    submitted: AtomicU64,
}

impl LinuxOutput {
    fn open(
        pcm_name: &str,
        format: PcmFormat,
        mode: OutputMode,
        device_id: String,
        device_name: String,
        fallback: Option<Fallback>,
    ) -> Result<Self, OutputError> {
        let bytes = bytes_per_frame(format).ok_or_else(|| {
            OutputError::FormatUnsupported("canais ou bits inválidos".to_string())
        })?;
        let name = CString::new(pcm_name)
            .map_err(|_| OutputError::Other("nome de PCM inválido".to_string()))?;
        let pcm = PCM::open(&name, Direction::Playback, false)
            .map_err(|error| output_error("open", error))?;
        let bit_perfect = mode == OutputMode::Exclusive;
        configure(&pcm, format, bit_perfect)?;
        Ok(Self {
            pcm,
            format,
            mode,
            bit_perfect,
            device_id,
            device_name,
            fallback,
            bytes_per_frame: bytes,
            submitted: AtomicU64::new(0),
        })
    }

    fn refresh_shared(&mut self) -> Result<(), OutputError> {
        self.pcm
            .prepare()
            .map_err(|error| output_error("prepare", error))
    }
}

impl Output for LinuxOutput {
    fn format(&self) -> PcmFormat {
        self.format
    }

    fn mode(&self) -> OutputMode {
        self.mode
    }

    fn bit_perfect(&self) -> bool {
        self.bit_perfect
    }

    fn device_id(&self) -> Option<String> {
        Some(self.device_id.clone()).filter(|id| !id.is_empty())
    }

    fn device_name(&self) -> Option<String> {
        Some(self.device_name.clone())
    }

    fn fallback(&self) -> Option<Fallback> {
        self.fallback.clone()
    }

    fn write(&mut self, pcm: &[u8]) -> Result<usize, OutputError> {
        let frames = pcm.len() / self.bytes_per_frame;
        if frames == 0 {
            return Ok(0);
        }
        let written = {
            let io = self.pcm.io_bytes();
            io.writei(pcm)
        };
        match written {
            Ok(written) => {
                self.submitted.fetch_add(written as u64, Ordering::Relaxed);
                Ok(written)
            }
            Err(error) if error.errno() == libc::EPIPE || error.errno() == libc::ESTRPIPE => {
                self.refresh_shared()?;
                Ok(0)
            }
            Err(error) => Err(output_error("write", error)),
        }
    }

    fn flush(&mut self) -> Result<(), OutputError> {
        if self.pcm.state() == State::Prepared {
            self.pcm
                .start()
                .map_err(|error| output_error("start", error))?;
        }
        Ok(())
    }

    fn played_frames(&self) -> u64 {
        let delay = self.pcm.delay().unwrap_or(0).max(0) as u64;
        self.submitted.load(Ordering::Relaxed).saturating_sub(delay)
    }

    fn pause(&mut self) -> Result<(), OutputError> {
        self.pcm
            .pause(true)
            .map_err(|error| output_error("pause", error))
    }

    fn resume(&mut self) -> Result<(), OutputError> {
        self.pcm
            .pause(false)
            .map_err(|error| output_error("resume", error))
    }

    fn drain(&mut self) {
        let _ = self.pcm.drain();
    }
}

impl Drop for LinuxOutput {
    fn drop(&mut self) {
        let _ = self.pcm.drop();
    }
}

#[derive(Default)]
pub struct LinuxFactory;

impl OutputFactory for LinuxFactory {
    fn open(
        &mut self,
        format: PcmFormat,
        device: Option<&str>,
        mode: OutputMode,
    ) -> Result<Box<dyn Output>, OutputError> {
        let (requested_id, requested_name) = match device {
            Some(id) if id != DEFAULT_DEVICE => (id.to_owned(), id.to_owned()),
            _ => (DEFAULT_DEVICE.to_owned(), DEFAULT_DEVICE_NAME.to_owned()),
        };

        match mode {
            OutputMode::Shared => Ok(Box::new(LinuxOutput::open(
                DEFAULT_DEVICE,
                format,
                OutputMode::Shared,
                DEFAULT_DEVICE.to_owned(),
                DEFAULT_DEVICE_NAME.to_owned(),
                None,
            )?)),
            OutputMode::Exclusive => {
                let (direct_id, direct_name) = direct_device(device).ok_or_else(|| {
                    OutputError::NotFound("nenhuma placa ALSA para o modo exclusivo".to_string())
                })?;
                match LinuxOutput::open(
                    &direct_id,
                    format,
                    OutputMode::Exclusive,
                    direct_id.clone(),
                    direct_name.clone(),
                    None,
                ) {
                    Ok(output) => Ok(Box::new(output)),
                    Err(refusal)
                        if matches!(
                            refusal,
                            OutputError::Busy(_) | OutputError::FormatUnsupported(_)
                        ) =>
                    {
                        let fallback = Some(Fallback {
                            reason: match refusal {
                                OutputError::Busy(_) => FallbackReason::DeviceBusy,
                                _ => FallbackReason::FormatUnsupported,
                            },
                            message: "exclusivo recusado; usando o padrão PipeWire".to_string(),
                        });
                        Ok(Box::new(LinuxOutput::open(
                            DEFAULT_DEVICE,
                            format,
                            OutputMode::Shared,
                            requested_id,
                            requested_name,
                            fallback,
                        )?))
                    }
                    Err(error) => Err(error),
                }
            }
        }
    }

    fn devices(&self) -> Result<Vec<DeviceInfo>, OutputError> {
        let mut devices = vec![DeviceInfo {
            id: DEFAULT_DEVICE.to_owned(),
            name: DEFAULT_DEVICE_NAME.to_owned(),
            is_default: true,
        }];
        for card in CardIter::new().filter_map(Result::ok) {
            devices.push(DeviceInfo {
                id: device_id(card.get_index()),
                name: card
                    .get_longname()
                    .or_else(|_| card.get_name())
                    .unwrap_or_else(|_| format!("Placa ALSA {}", card.get_index())),
                is_default: false,
            });
        }
        Ok(devices)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PCM24: PcmFormat = PcmFormat {
        sample_rate: 48_000,
        channels: 2,
        bits: 24,
        valid_bits: 24,
    };

    #[test]
    fn format_mapping_is_closed() {
        assert_eq!(alsa_format(PCM24), Some(Format::s24_3()));
        assert_eq!(
            alsa_format(PcmFormat {
                bits: 16,
                valid_bits: 16,
                ..PCM24
            }),
            Some(Format::s16())
        );
        assert_eq!(
            alsa_format(PcmFormat {
                bits: 32,
                valid_bits: 24,
                ..PCM24
            }),
            Some(Format::s24())
        );
        assert_eq!(
            alsa_format(PcmFormat {
                bits: 32,
                valid_bits: 32,
                ..PCM24
            }),
            Some(Format::s32())
        );
        assert_eq!(
            alsa_format(PcmFormat {
                bits: 20,
                valid_bits: 20,
                ..PCM24
            }),
            None
        );
    }

    #[test]
    fn bytes_per_frame_matches_the_container() {
        assert_eq!(bytes_per_frame(PCM24), Some(6));
        assert_eq!(
            bytes_per_frame(PcmFormat {
                channels: 2,
                bits: 32,
                valid_bits: 24,
                ..PCM24
            }),
            Some(8)
        );
        assert_eq!(
            bytes_per_frame(PcmFormat {
                channels: 0,
                ..PCM24
            }),
            None
        );
    }

    #[test]
    fn devices_include_the_pipewire_default() {
        let devices = LinuxFactory.devices().expect("listar dispositivos");
        assert!(devices
            .iter()
            .any(|device| device.id == DEFAULT_DEVICE && device.is_default));
    }

    #[test]
    fn exclusive_error_is_classified() {
        assert!(matches!(
            output_error("busy", alsa::Error::new("test", libc::EBUSY)),
            OutputError::Busy(_)
        ));
        assert!(matches!(
            output_error("format", alsa::Error::new("test", libc::EINVAL)),
            OutputError::FormatUnsupported(_)
        ));
        assert!(matches!(
            output_error("missing", alsa::Error::new("test", libc::ENOENT)),
            OutputError::NotFound(_)
        ));
    }
}
