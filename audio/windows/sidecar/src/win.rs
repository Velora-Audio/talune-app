use std::time::{Duration, Instant};
use talune_audio_interface::{
    DeviceInfo, Fallback, FallbackReason, Output, OutputError, OutputFactory, OutputMode, PcmFormat,
};
use wasapi::*;

const DEVICE_INVALIDATED: u32 = 0x8889_0004;
const UNSUPPORTED_FORMAT: u32 = 0x8889_0008;
const DEVICE_IN_USE: u32 = 0x8889_000A;
const EXCLUSIVE_NOT_ALLOWED: u32 = 0x8889_000E;
const ELEMENT_NOT_FOUND: u32 = 0x8007_0490;
const EVENT_WAIT_MS: u32 = 50;
const POLL_WAIT: Duration = Duration::from_millis(5);
const DRAIN_TIMEOUT: Duration = Duration::from_secs(2);

fn output_error(context: &str, error: WasapiError) -> OutputError {
    let message = format!("{context}: {error}");
    match &error {
        WasapiError::Windows(inner) => match inner.code().0 as u32 {
            DEVICE_INVALIDATED => OutputError::Disconnected(message),
            DEVICE_IN_USE | EXCLUSIVE_NOT_ALLOWED => OutputError::Busy(message),
            UNSUPPORTED_FORMAT => OutputError::FormatUnsupported(message),
            ELEMENT_NOT_FOUND => OutputError::NotFound(message),
            _ => OutputError::Other(message),
        },
        WasapiError::DeviceNotFound(_) => OutputError::NotFound(message),
        WasapiError::UnsupportedFormat => OutputError::FormatUnsupported(message),
        _ => OutputError::Other(message),
    }
}

fn initialize_com() -> Result<(), OutputError> {
    initialize_mta()
        .ok()
        .map_err(|error| OutputError::Other(format!("COM: {error:?}")))
}

pub struct WasapiOutput {
    client: AudioClient,
    render: AudioRenderClient,
    event: Option<Handle>,
    format: PcmFormat,
    blockalign: usize,
    buffer_frames: usize,
    mode: OutputMode,
    full_buffers: bool,
    device_id: String,
    device_name: String,
    fallback: Option<Fallback>,
    staged: Vec<u8>,
    submitted: u64,
    started: bool,
}

impl WasapiOutput {
    fn from_client(
        client: AudioClient,
        format: &WaveFormat,
        mode: OutputMode,
        with_event: bool,
        device: &Device,
        fallback: Option<Fallback>,
    ) -> Result<Self, OutputError> {
        let event = if with_event {
            Some(
                client
                    .set_get_eventhandle()
                    .map_err(|error| output_error("event", error))?,
            )
        } else {
            None
        };
        let render = client
            .get_audiorenderclient()
            .map_err(|error| output_error("render", error))?;
        let buffer_frames = client
            .get_buffer_size()
            .map_err(|error| output_error("buffer size", error))?
            as usize;
        Ok(Self {
            client,
            render,
            event,
            format: PcmFormat {
                sample_rate: format.get_samplespersec(),
                channels: format.get_nchannels(),
                bits: format.get_bitspersample(),
                valid_bits: format.get_validbitspersample(),
            },
            blockalign: format.get_blockalign() as usize,
            buffer_frames,
            mode,
            full_buffers: mode == OutputMode::Exclusive && with_event,
            device_id: device.get_id().unwrap_or_default(),
            device_name: device
                .get_friendlyname()
                .unwrap_or_else(|_| "(sem nome)".to_string()),
            fallback,
            staged: Vec::new(),
            submitted: 0,
            started: false,
        })
    }

    fn start(&mut self) -> Result<(), OutputError> {
        if !self.started {
            self.client
                .start_stream()
                .map_err(|error| output_error("start", error))?;
            self.started = true;
        }
        Ok(())
    }

    fn wait(&self) -> Result<(), OutputError> {
        match self.event.as_ref() {
            Some(event) => match event.wait_for_event(EVENT_WAIT_MS) {
                Ok(()) | Err(WasapiError::EventTimeout) => Ok(()),
                Err(error) => Err(output_error("event", error)),
            },
            None => {
                std::thread::sleep(POLL_WAIT);
                Ok(())
            }
        }
    }

    fn submit(&mut self, data: &[u8], frames: usize) -> Result<(), OutputError> {
        self.render
            .write_to_device(frames, data, None)
            .map_err(|error| output_error("write", error))?;
        self.submitted += frames as u64;
        Ok(())
    }

    fn submit_staged(&mut self) -> Result<(), OutputError> {
        if self.started {
            self.wait()?;
        }
        let staged = std::mem::take(&mut self.staged);
        let result = self.submit(&staged, self.buffer_frames);
        self.staged = staged;
        result?;
        self.staged.clear();
        self.start()
    }

    fn write_full_buffers(&mut self, pcm: &[u8]) -> Result<usize, OutputError> {
        let buffer_bytes = self.buffer_frames * self.blockalign;
        if self.staged.len() == buffer_bytes {
            self.submit_staged()?;
            return Ok(0);
        }
        let room = (buffer_bytes - self.staged.len()) / self.blockalign;
        let frames = room.min(pcm.len() / self.blockalign);
        self.staged
            .extend_from_slice(&pcm[..frames * self.blockalign]);
        if self.staged.len() == buffer_bytes {
            self.submit_staged()?;
        }
        Ok(frames)
    }

    fn write_available(&mut self, pcm: &[u8]) -> Result<usize, OutputError> {
        if self.started {
            self.wait()?;
        }
        let available = self
            .client
            .get_available_space_in_frames()
            .map_err(|error| output_error("space", error))? as usize;
        let frames = available.min(pcm.len() / self.blockalign);
        if frames == 0 {
            return Ok(0);
        }
        self.submit(&pcm[..frames * self.blockalign], frames)?;
        self.start()?;
        Ok(frames)
    }

    fn padding(&self) -> u64 {
        self.client
            .get_current_padding()
            .map(u64::from)
            .unwrap_or(0)
    }
}

impl Output for WasapiOutput {
    fn format(&self) -> PcmFormat {
        self.format
    }

    fn mode(&self) -> OutputMode {
        self.mode
    }

    fn bit_perfect(&self) -> bool {
        self.mode == OutputMode::Exclusive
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
        if self.full_buffers {
            self.write_full_buffers(pcm)
        } else {
            self.write_available(pcm)
        }
    }

    fn flush(&mut self) -> Result<(), OutputError> {
        if !self.full_buffers || self.staged.is_empty() {
            return Ok(());
        }
        self.staged.resize(self.buffer_frames * self.blockalign, 0);
        self.submit_staged()
    }

    fn played_frames(&self) -> u64 {
        self.submitted.saturating_sub(self.padding())
    }

    fn pause(&mut self) -> Result<(), OutputError> {
        if self.started {
            self.client
                .stop_stream()
                .map_err(|error| output_error("pause", error))?;
            self.started = false;
        }
        Ok(())
    }

    fn resume(&mut self) -> Result<(), OutputError> {
        self.start()
    }

    fn drain(&mut self) {
        if self.flush().is_err() {
            return;
        }
        let deadline = Instant::now() + DRAIN_TIMEOUT;
        while self.started && Instant::now() < deadline && self.padding() > 0 {
            if self.wait().is_err() {
                break;
            }
        }
    }
}

impl Drop for WasapiOutput {
    fn drop(&mut self) {
        if self.started {
            let _ = self.client.stop_stream();
        }
    }
}

pub struct WasapiFactory;

fn exclusive_candidates(wanted: PcmFormat) -> Vec<PcmFormat> {
    let alternate = match (wanted.bits, wanted.valid_bits) {
        (24, 24) => Some(32),
        (32, 24) => Some(24),
        _ => None,
    };
    match alternate {
        Some(bits) => vec![wanted, PcmFormat { bits, ..wanted }],
        None => vec![wanted],
    }
}

impl OutputFactory for WasapiFactory {
    fn open(
        &mut self,
        format: PcmFormat,
        device: Option<&str>,
        mode: OutputMode,
    ) -> Result<Box<dyn Output>, OutputError> {
        initialize_com()?;
        let enumerator =
            DeviceEnumerator::new().map_err(|error| output_error("enumerator", error))?;
        let (device, used_default) = resolve_device(&enumerator, device)?;
        let fallback = used_default.then(|| Fallback {
            reason: FallbackReason::DeviceNotFound,
            message: "dispositivo não encontrado; usando o padrão".to_string(),
        });
        let desired = WaveFormat::new(
            usize::from(format.bits),
            usize::from(format.valid_bits),
            &SampleType::Int,
            format.sample_rate as usize,
            usize::from(format.channels),
            None,
        );
        let output = match mode {
            OutputMode::Exclusive => {
                open_exclusive(&device, format, fallback).map_err(exclusive_refusal)?
            }
            OutputMode::Shared => open_shared(&device, &desired, fallback)?,
        };
        Ok(Box::new(output))
    }

    fn devices(&self) -> Result<Vec<DeviceInfo>, OutputError> {
        list_devices()
    }
}

fn exclusive_refusal(error: OutputError) -> OutputError {
    match error {
        OutputError::Other(message) => OutputError::FormatUnsupported(message),
        other => other,
    }
}

fn open_exclusive(
    device: &Device,
    format: PcmFormat,
    fallback: Option<Fallback>,
) -> Result<WasapiOutput, OutputError> {
    let probe = device
        .get_iaudioclient()
        .map_err(|error| output_error("client", error))?;
    let mut last = OutputError::FormatUnsupported("exclusivo indisponível".to_string());
    for candidate in exclusive_candidates(format) {
        let wanted = WaveFormat::new(
            usize::from(candidate.bits),
            usize::from(candidate.valid_bits),
            &SampleType::Int,
            candidate.sample_rate as usize,
            usize::from(candidate.channels),
            None,
        );
        let negotiated = match probe.is_supported_exclusive_with_quirks(&wanted) {
            Ok(negotiated) => negotiated,
            Err(error) => {
                last = output_error("formato exclusivo", error);
                continue;
            }
        };
        if !matches_candidate(&negotiated, candidate) {
            last = OutputError::FormatUnsupported(
                "formato exclusivo diferente do decodificado".to_string(),
            );
            continue;
        }
        match initialize_exclusive(device, &negotiated, fallback.clone()) {
            Ok(output) => return Ok(output),
            Err(error) => last = error,
        }
    }
    Err(last)
}

fn initialize_exclusive(
    device: &Device,
    negotiated: &WaveFormat,
    fallback: Option<Fallback>,
) -> Result<WasapiOutput, OutputError> {
    let probe = device
        .get_iaudioclient()
        .map_err(|error| output_error("client", error))?;
    let minimum_period = probe
        .get_device_period()
        .map(|(_, minimum)| minimum)
        .unwrap_or(0);
    let mut periods = Vec::new();
    for target in [200_000i64, 3 * minimum_period / 2] {
        if let Ok(period) = probe.calculate_aligned_period_near(target, Some(128), negotiated) {
            if !periods.contains(&period) {
                periods.push(period);
            }
        }
    }
    if periods.is_empty() {
        periods.push(minimum_period);
    }
    let mut last = OutputError::FormatUnsupported("exclusivo indisponível".to_string());
    for period in periods {
        let modes = [
            (StreamMode::EventsExclusive { period_hns: period }, true),
            (
                StreamMode::PollingExclusive {
                    buffer_duration_hns: period * 4,
                    period_hns: period,
                },
                false,
            ),
        ];
        for (stream_mode, with_event) in modes {
            let mut client = device
                .get_iaudioclient()
                .map_err(|error| output_error("client", error))?;
            match client.initialize_client(negotiated, &Direction::Render, &stream_mode) {
                Ok(()) => {
                    return WasapiOutput::from_client(
                        client,
                        negotiated,
                        OutputMode::Exclusive,
                        with_event,
                        device,
                        fallback,
                    );
                }
                Err(error) => last = output_error("exclusivo", error),
            }
        }
    }
    Err(last)
}

fn open_shared(
    device: &Device,
    desired: &WaveFormat,
    fallback: Option<Fallback>,
) -> Result<WasapiOutput, OutputError> {
    let mut client = device
        .get_iaudioclient()
        .map_err(|error| output_error("client", error))?;
    let (default_period, _) = client
        .get_device_period()
        .map_err(|error| output_error("period", error))?;
    client
        .initialize_client(
            desired,
            &Direction::Render,
            &StreamMode::EventsShared {
                autoconvert: true,
                buffer_duration_hns: default_period,
            },
        )
        .map_err(|error| output_error("shared", error))?;
    WasapiOutput::from_client(client, desired, OutputMode::Shared, true, device, fallback)
}

fn resolve_device(
    enumerator: &DeviceEnumerator,
    selector: Option<&str>,
) -> Result<(Device, bool), OutputError> {
    if let Some(value) = selector {
        if let Ok(device) = enumerator.get_device(value) {
            return Ok((device, false));
        }
        if let Ok(collection) = enumerator.get_device_collection(&Direction::Render) {
            if let Ok(device) = collection.get_device_with_name(value) {
                return Ok((device, false));
            }
        }
    }
    let device = enumerator
        .get_default_device(&Direction::Render)
        .map_err(|error| output_error("device", error))?;
    Ok((device, selector.is_some()))
}

fn matches_candidate(format: &WaveFormat, wanted: PcmFormat) -> bool {
    format.get_samplespersec() == wanted.sample_rate
        && format.get_nchannels() == wanted.channels
        && format.get_bitspersample() == wanted.bits
        && format.get_validbitspersample() == wanted.valid_bits
        && matches!(format.get_subformat(), Ok(SampleType::Int))
}

const PROBE_RATES: [u32; 9] = [
    44_100, 48_000, 88_200, 96_000, 176_400, 192_000, 352_800, 384_000, 768_000,
];
const PROBE_DEPTHS: [(u16, u16); 4] = [(16, 16), (24, 24), (32, 24), (32, 32)];

pub fn probe_exclusive_formats(device: Option<&str>) -> Result<Vec<PcmFormat>, OutputError> {
    initialize_com()?;
    let enumerator = DeviceEnumerator::new().map_err(|error| output_error("enumerator", error))?;
    let (device, _) = resolve_device(&enumerator, device)?;
    let probe = device
        .get_iaudioclient()
        .map_err(|error| output_error("client", error))?;
    let mut supported = Vec::new();
    for sample_rate in PROBE_RATES {
        for (bits, valid_bits) in PROBE_DEPTHS {
            let wanted = WaveFormat::new(
                usize::from(bits),
                usize::from(valid_bits),
                &SampleType::Int,
                sample_rate as usize,
                2,
                None,
            );
            if let Ok(negotiated) = probe.is_supported_exclusive_with_quirks(&wanted) {
                let layout = PcmFormat {
                    sample_rate: negotiated.get_samplespersec(),
                    channels: negotiated.get_nchannels(),
                    bits: negotiated.get_bitspersample(),
                    valid_bits: negotiated.get_validbitspersample(),
                };
                if !supported.contains(&layout) {
                    supported.push(layout);
                }
            }
        }
    }
    Ok(supported)
}

pub fn list_devices() -> Result<Vec<DeviceInfo>, OutputError> {
    initialize_com()?;
    let enumerator = DeviceEnumerator::new().map_err(|error| output_error("enumerator", error))?;
    let default_id = enumerator
        .get_default_device(&Direction::Render)
        .ok()
        .and_then(|device| device.get_id().ok());
    let collection = enumerator
        .get_device_collection(&Direction::Render)
        .map_err(|error| output_error("collection", error))?;
    let mut devices = Vec::new();
    for device in (&collection).into_iter().flatten() {
        let Ok(id) = device.get_id() else { continue };
        let name = device
            .get_friendlyname()
            .unwrap_or_else(|_| "(sem nome)".to_string());
        devices.push(DeviceInfo {
            is_default: default_id.as_deref() == Some(id.as_str()),
            id,
            name,
        });
    }
    devices.sort_by(|left, right| {
        right
            .is_default
            .cmp(&left.is_default)
            .then(left.name.cmp(&right.name))
    });
    Ok(devices)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn format(sample_rate: u32, channels: u16, bits: u16, valid_bits: u16) -> PcmFormat {
        PcmFormat {
            sample_rate,
            channels,
            bits,
            valid_bits,
        }
    }

    #[test]
    fn candidate_keeps_exact_layout_first() {
        let negotiated = WaveFormat::new(32, 24, &SampleType::Int, 96_000, 2, None);
        assert!(matches_candidate(&negotiated, format(96_000, 2, 32, 24)));
        assert!(!matches_candidate(&negotiated, format(48_000, 2, 32, 24)));

        let float = WaveFormat::new(32, 24, &SampleType::Float, 96_000, 2, None);
        assert!(!matches_candidate(&float, format(96_000, 2, 32, 24)));
    }

    #[test]
    fn packed_24_is_followed_by_padded_24() {
        assert_eq!(
            exclusive_candidates(format(192_000, 2, 24, 24)),
            vec![format(192_000, 2, 24, 24), format(192_000, 2, 32, 24)]
        );
    }

    #[test]
    fn padded_24_is_followed_by_packed_24() {
        assert_eq!(
            exclusive_candidates(format(192_000, 2, 32, 24)),
            vec![format(192_000, 2, 32, 24), format(192_000, 2, 24, 24)]
        );
    }

    #[test]
    fn other_depths_keep_a_single_candidate() {
        assert_eq!(
            exclusive_candidates(format(44_100, 2, 16, 16)),
            vec![format(44_100, 2, 16, 16)]
        );
        assert_eq!(
            exclusive_candidates(format(48_000, 2, 32, 32)),
            vec![format(48_000, 2, 32, 32)]
        );
    }

    #[test]
    fn alternate_container_keeps_rate_channels_and_valid_bits() {
        for wanted in [format(192_000, 2, 24, 24), format(192_000, 2, 32, 24)] {
            for candidate in exclusive_candidates(wanted) {
                assert_eq!(candidate.sample_rate, wanted.sample_rate);
                assert_eq!(candidate.channels, wanted.channels);
                assert_eq!(candidate.valid_bits, wanted.valid_bits);
            }
        }
    }

    #[test]
    #[ignore]
    fn probe_lists_exclusive_layouts_on_hardware() {
        let layouts = match probe_exclusive_formats(None) {
            Ok(layouts) => layouts,
            Err(error) => {
                eprintln!("probe indisponível nesta máquina: {error}");
                return;
            }
        };
        eprintln!("layouts exclusivos medidos no dispositivo padrão:");
        for layout in &layouts {
            eprintln!(
                "{} Hz {}ch bits {} válidos {}",
                layout.sample_rate, layout.channels, layout.bits, layout.valid_bits
            );
        }
    }
}
