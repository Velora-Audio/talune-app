use crate::default::{reopen_fallback, write_recovery, DeviceEvent, DeviceSelection};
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
const DRAIN_TIMEOUT: Duration = Duration::from_secs(2);
const EXCLUSIVE_BUFFER_PERIODS: i64 = 16;
const DRAIN_BLIND_WAITS: u32 = 2;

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

pub(crate) fn initialize_com() -> Result<(), OutputError> {
    initialize_mta()
        .ok()
        .map_err(|error| OutputError::Other(format!("COM: {error:?}")))
}

pub(crate) fn default_device(enumerator: &DeviceEnumerator) -> Result<Device, OutputError> {
    enumerator
        .get_default_device(&Direction::Render)
        .map_err(|error| output_error("device", error))
}

pub struct WasapiOutput {
    client: AudioClient,
    render: AudioRenderClient,
    event: Option<Handle>,
    format: PcmFormat,
    blockalign: usize,
    input_stride: usize,
    map: ContainerMap,
    buffer_frames: usize,
    mode: OutputMode,
    full_buffers: bool,
    device_id: String,
    device_name: String,
    fallback: Option<Fallback>,
    staged: Vec<u8>,
    xlat: Vec<u8>,
    submitted: u64,
    started: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ContainerMap {
    Direct,
    Expand24in32,
    Pack32to24,
}

fn stride(layout: PcmFormat) -> usize {
    usize::from(layout.channels) * usize::from(layout.bits) / 8
}

fn container_map(source: PcmFormat, device: PcmFormat) -> Option<ContainerMap> {
    if source == device {
        return Some(ContainerMap::Direct);
    }
    if source.sample_rate != device.sample_rate
        || source.channels != device.channels
        || source.valid_bits != device.valid_bits
    {
        return None;
    }
    match (source.bits, device.bits) {
        (24, 32) => Some(ContainerMap::Expand24in32),
        (32, 24) => Some(ContainerMap::Pack32to24),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WritePlan {
    frames: usize,
    start: bool,
}

fn padding_is_measurable(mode: OutputMode, with_event: bool) -> bool {
    !(mode == OutputMode::Exclusive && with_event)
}

fn poll_wait(sample_rate: u32) -> Duration {
    let frames = 256u64;
    let millis = frames * 1000 / u64::from(sample_rate.max(1));
    Duration::from_millis(millis.clamp(1, 5))
}

fn prefilled(mode: OutputMode, queued: u64, buffer_frames: usize) -> bool {
    mode == OutputMode::Shared || queued >= buffer_frames as u64
}

fn plan_write(
    mode: OutputMode,
    available_frames: usize,
    pending_frames: usize,
    submitted: u64,
    buffer_frames: usize,
) -> WritePlan {
    let frames = available_frames.min(pending_frames);
    let queued = submitted.saturating_add(frames as u64);
    WritePlan {
        frames,
        start: frames > 0 && prefilled(mode, queued, buffer_frames),
    }
}

fn expand_24_in_32(input: &[u8], channels: usize, output: &mut Vec<u8>) {
    if channels == 0 {
        return;
    }
    output.reserve(input.len() / 3 * 4);
    for frame in input.chunks_exact(3 * channels) {
        let (samples, _) = frame.as_chunks::<3>();
        for sample in samples {
            output.push(0);
            output.extend_from_slice(sample);
        }
    }
}

fn pack_32_to_24(input: &[u8], channels: usize, output: &mut Vec<u8>) {
    if channels == 0 {
        return;
    }
    output.reserve(input.len() / 4 * 3);
    for frame in input.chunks_exact(4 * channels) {
        let (samples, _) = frame.as_chunks::<4>();
        for sample in samples {
            output.extend_from_slice(&sample[1..]);
        }
    }
}

impl WasapiOutput {
    fn from_client(
        client: AudioClient,
        negotiated: &WaveFormat,
        source: PcmFormat,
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
        let device_layout = PcmFormat {
            sample_rate: negotiated.get_samplespersec(),
            channels: negotiated.get_nchannels(),
            bits: negotiated.get_bitspersample(),
            valid_bits: negotiated.get_validbitspersample(),
        };
        let map = container_map(source, device_layout).ok_or_else(|| {
            OutputError::FormatUnsupported(
                "container exclusivo diferente do decodificado".to_string(),
            )
        })?;
        let input_stride = stride(source);
        let blockalign = negotiated.get_blockalign() as usize;
        if input_stride == 0 || blockalign == 0 || blockalign != stride(device_layout) {
            return Err(OutputError::FormatUnsupported(
                "container exclusivo diferente do decodificado".to_string(),
            ));
        }
        Ok(Self {
            client,
            render,
            event,
            format: source,
            blockalign,
            input_stride,
            map,
            buffer_frames,
            mode,
            full_buffers: mode == OutputMode::Exclusive && with_event,
            device_id: device.get_id().unwrap_or_default(),
            device_name: device
                .get_friendlyname()
                .unwrap_or_else(|_| "(sem nome)".to_string()),
            fallback,
            staged: Vec::new(),
            xlat: Vec::new(),
            submitted: 0,
            started: false,
        })
    }

    pub fn reopen_shared_default(&mut self, event: DeviceEvent) -> Result<Fallback, OutputError> {
        if self.mode != OutputMode::Shared {
            return Err(OutputError::Other(
                "reabertura automática só no compartilhado".to_string(),
            ));
        }
        initialize_com()?;
        let enumerator =
            DeviceEnumerator::new().map_err(|error| output_error("enumerator", error))?;
        let (device, _) = resolve_device(&enumerator, None)?;
        let desired = WaveFormat::new(
            usize::from(self.format.bits),
            usize::from(self.format.valid_bits),
            &SampleType::Int,
            self.format.sample_rate as usize,
            usize::from(self.format.channels),
            None,
        );
        let fallback = reopen_fallback(&event);
        let mut fresh = open_shared(&device, &desired, self.format, Some(fallback.clone()))?;
        fresh.submitted = self.submitted.max(fresh.submitted);
        *self = fresh;
        Ok(fallback)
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
                std::thread::sleep(poll_wait(self.format.sample_rate));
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

    fn write_device(&mut self, pcm: &[u8]) -> Result<usize, OutputError> {
        if self.full_buffers {
            self.write_full_buffers(pcm)
        } else {
            self.write_available(pcm)
        }
    }

    fn write_once(&mut self, pcm: &[u8]) -> Result<usize, OutputError> {
        if self.map == ContainerMap::Direct {
            return self.write_device(pcm);
        }
        let frames = pcm.len() / self.input_stride;
        self.translate_into(&pcm[..frames * self.input_stride]);
        let staged = std::mem::take(&mut self.xlat);
        let result = self.write_device(&staged);
        self.xlat = staged;
        result
    }

    fn translate_into(&mut self, input: &[u8]) {
        self.xlat.clear();
        match self.map {
            ContainerMap::Direct => self.xlat.extend_from_slice(input),
            ContainerMap::Expand24in32 => {
                expand_24_in_32(input, usize::from(self.format.channels), &mut self.xlat)
            }
            ContainerMap::Pack32to24 => {
                pack_32_to_24(input, usize::from(self.format.channels), &mut self.xlat)
            }
        }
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
        let available = self
            .client
            .get_available_space_in_frames()
            .map_err(|error| output_error("space", error))? as usize;
        let plan = plan_write(
            self.mode,
            available,
            pcm.len() / self.blockalign,
            self.submitted,
            self.buffer_frames,
        );
        if plan.frames > 0 {
            self.submit(&pcm[..plan.frames * self.blockalign], plan.frames)?;
            if plan.start {
                self.start()?;
            }
            return Ok(plan.frames);
        }
        if !self.started || pcm.len() < self.blockalign {
            return Ok(0);
        }
        self.wait()?;
        let available = self
            .client
            .get_available_space_in_frames()
            .map_err(|error| output_error("space", error))? as usize;
        let plan = plan_write(
            self.mode,
            available,
            pcm.len() / self.blockalign,
            self.submitted,
            self.buffer_frames,
        );
        if plan.frames == 0 {
            return Ok(0);
        }
        self.submit(&pcm[..plan.frames * self.blockalign], plan.frames)?;
        if plan.start {
            self.start()?;
        }
        Ok(plan.frames)
    }

    fn padding(&self) -> u64 {
        self.client
            .get_current_padding()
            .map(u64::from)
            .unwrap_or(0)
    }

    fn drain_measured(&mut self) {
        let deadline = Instant::now() + DRAIN_TIMEOUT;
        while Instant::now() < deadline && self.padding() > 0 {
            if self.wait().is_err() {
                return;
            }
        }
    }

    fn drain_blind(&mut self) {
        for _ in 0..DRAIN_BLIND_WAITS {
            if self.wait().is_err() {
                return;
            }
        }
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
        match self.write_once(pcm) {
            Err(error) => {
                if write_recovery(self.mode, &error).is_none() {
                    return Err(error);
                }
                match self.reopen_shared_default(DeviceEvent::StreamInvalidated) {
                    Ok(_) => self.write_once(pcm),
                    Err(_) => Err(error),
                }
            }
            ok => ok,
        }
    }

    fn flush(&mut self) -> Result<(), OutputError> {
        if self.full_buffers {
            if self.staged.is_empty() {
                return Ok(());
            }
            self.staged.resize(self.buffer_frames * self.blockalign, 0);
            return self.submit_staged();
        }
        if self.started || self.submitted == 0 {
            return Ok(());
        }
        self.start()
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
        if self.flush().is_err() || !self.started {
            return;
        }
        if padding_is_measurable(self.mode, self.event.is_some()) {
            self.drain_measured();
        } else {
            self.drain_blind();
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
            OutputMode::Exclusive => match open_exclusive(&device, format, fallback.clone()) {
                Ok(output) => output,
                Err(error)
                    if matches!(
                        error,
                        OutputError::Busy(_) | OutputError::FormatUnsupported(_)
                    ) =>
                {
                    open_shared_after_refusal(&device, &desired, format, fallback, error)?
                }
                Err(error) => return Err(exclusive_refusal(error)),
            },
            OutputMode::Shared => open_shared(&device, &desired, format, fallback)?,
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

fn refusal_fallback(error: &OutputError, existing: Option<Fallback>) -> Option<Fallback> {
    if existing.is_some() {
        return existing;
    }
    let (reason, message) = match error {
        OutputError::Busy(_) => (
            FallbackReason::DeviceBusy,
            "dispositivo em uso no exclusivo; usando shared",
        ),
        OutputError::FormatUnsupported(_) => (
            FallbackReason::FormatUnsupported,
            "formato recusado no exclusivo; usando shared",
        ),
        _ => return None,
    };
    Some(Fallback {
        reason,
        message: message.to_string(),
    })
}

fn open_shared_after_refusal(
    device: &Device,
    desired: &WaveFormat,
    source: PcmFormat,
    fallback: Option<Fallback>,
    refusal: OutputError,
) -> Result<WasapiOutput, OutputError> {
    let declared = refusal_fallback(&refusal, fallback);
    match open_shared(device, desired, source, declared) {
        Ok(output) => Ok(output),
        Err(_) => Err(refusal),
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
        match initialize_exclusive(device, &negotiated, format, fallback.clone()) {
            Ok(output) => return Ok(output),
            Err(error) => last = error,
        }
    }
    Err(last)
}

fn exclusive_stream_modes(period_hns: i64) -> [(StreamMode, bool); 2] {
    [
        (
            StreamMode::PollingExclusive {
                buffer_duration_hns: period_hns * EXCLUSIVE_BUFFER_PERIODS,
                period_hns,
            },
            false,
        ),
        (StreamMode::EventsExclusive { period_hns }, true),
    ]
}

fn initialize_exclusive(
    device: &Device,
    negotiated: &WaveFormat,
    source: PcmFormat,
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
        for (stream_mode, with_event) in exclusive_stream_modes(period) {
            let mut client = device
                .get_iaudioclient()
                .map_err(|error| output_error("client", error))?;
            match client.initialize_client(negotiated, &Direction::Render, &stream_mode) {
                Ok(()) => {
                    return WasapiOutput::from_client(
                        client,
                        negotiated,
                        source,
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
    source: PcmFormat,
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
    WasapiOutput::from_client(
        client,
        desired,
        source,
        OutputMode::Shared,
        true,
        device,
        fallback,
    )
}

fn resolve_device(
    enumerator: &DeviceEnumerator,
    selector: Option<&str>,
) -> Result<(Device, bool), OutputError> {
    if DeviceSelection::normalize(selector) == DeviceSelection::Default {
        return Ok((default_device(enumerator)?, false));
    }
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
    Ok((default_device(enumerator)?, selector.is_some()))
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
    fn refusal_maps_busy_and_format_to_a_declared_fallback() {
        let busy = refusal_fallback(&OutputError::Busy("ocupado".to_string()), None);
        assert_eq!(
            busy.as_ref().map(|fallback| fallback.reason),
            Some(FallbackReason::DeviceBusy)
        );
        assert!(busy
            .as_ref()
            .is_some_and(|fallback| !fallback.message.is_empty()));
        let format = refusal_fallback(
            &OutputError::FormatUnsupported("recusado".to_string()),
            None,
        );
        assert_eq!(
            format.as_ref().map(|fallback| fallback.reason),
            Some(FallbackReason::FormatUnsupported)
        );
        assert!(format
            .as_ref()
            .is_some_and(|fallback| !fallback.message.is_empty()));
        for hard in [
            OutputError::Disconnected("caiu".to_string()),
            OutputError::NotFound("sumiu".to_string()),
            OutputError::Other("interno".to_string()),
        ] {
            assert_eq!(refusal_fallback(&hard, None), None);
        }
    }

    #[test]
    fn refusal_keeps_an_existing_device_fallback() {
        let existing = Some(Fallback {
            reason: FallbackReason::DeviceNotFound,
            message: "dispositivo não encontrado; usando o padrão".to_string(),
        });
        assert_eq!(
            refusal_fallback(&OutputError::Busy("ocupado".to_string()), existing.clone()),
            existing
        );
        assert_eq!(
            refusal_fallback(
                &OutputError::FormatUnsupported("recusado".to_string()),
                existing.clone()
            ),
            existing
        );
    }

    #[test]
    fn exclusive_refusal_falls_back_to_shared_with_a_declared_reason() {
        let wanted = format(192_000, 2, 24, 24);
        let supported = match probe_exclusive_formats(None) {
            Ok(layouts) => layouts,
            Err(error) => {
                eprintln!("sonda indisponível nesta máquina: {error}");
                return;
            }
        };
        if supported.contains(&wanted) {
            eprintln!("dispositivo aceita 192k exclusivo; coberto pelos testes de hardware");
            return;
        }
        let mut factory = WasapiFactory;
        let output = match factory.open(wanted, None, OutputMode::Exclusive) {
            Ok(output) => output,
            Err(OutputError::NotFound(_)) => {
                eprintln!("sem dispositivo de saída nesta máquina");
                return;
            }
            Err(error) => {
                assert_eq!(
                    error,
                    OutputError::FormatUnsupported("formato recusado".to_string()),
                    "recusa inesperada: {error}"
                );
                return;
            }
        };
        assert_eq!(output.mode(), OutputMode::Shared);
        assert!(!output.bit_perfect());
        assert_eq!(output.format(), wanted);
        assert_eq!(
            output.fallback().map(|fallback| fallback.reason),
            Some(FallbackReason::FormatUnsupported)
        );
    }

    #[test]
    fn expand_keeps_the_sign_of_negative_24_bit_samples() {
        let mut expanded = Vec::new();
        expand_24_in_32(&[0x00, 0x00, 0x80], 1, &mut expanded);
        assert_eq!(expanded, vec![0x00, 0x00, 0x00, 0x80]);
        assert_eq!(i32::from_le_bytes([0x00, 0x00, 0x00, 0x80]), i32::MIN);
        let mut repacked = Vec::new();
        pack_32_to_24(&expanded, 1, &mut repacked);
        assert_eq!(repacked, vec![0x00, 0x00, 0x80]);
        let mut full_scale = Vec::new();
        expand_24_in_32(&[0xFF, 0xFF, 0xFF], 1, &mut full_scale);
        assert_eq!(full_scale, vec![0x00, 0xFF, 0xFF, 0xFF]);
        assert_eq!(i32::from_le_bytes([0x00, 0xFF, 0xFF, 0xFF]), -256);
        let mut back = Vec::new();
        pack_32_to_24(&full_scale, 1, &mut back);
        assert_eq!(back, vec![0xFF, 0xFF, 0xFF]);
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
    fn stride_uses_container_bits_not_valid_bits() {
        assert_eq!(stride(format(192_000, 2, 32, 24)), 8);
        assert_eq!(stride(format(192_000, 2, 24, 24)), 6);
        assert_eq!(stride(format(48_000, 2, 16, 16)), 4);
    }

    #[test]
    fn identical_layouts_need_no_translation() {
        let layout = format(192_000, 2, 32, 24);
        assert_eq!(container_map(layout, layout), Some(ContainerMap::Direct));
    }

    #[test]
    fn alternate_24_bit_containers_translate() {
        let packed = format(192_000, 2, 24, 24);
        let padded = format(192_000, 2, 32, 24);
        assert_eq!(
            container_map(packed, padded),
            Some(ContainerMap::Expand24in32)
        );
        assert_eq!(
            container_map(padded, packed),
            Some(ContainerMap::Pack32to24)
        );
    }

    #[test]
    fn translation_rejects_any_other_difference() {
        let padded = format(192_000, 2, 32, 24);
        assert_eq!(container_map(padded, format(96_000, 2, 32, 24)), None);
        assert_eq!(container_map(padded, format(192_000, 1, 32, 24)), None);
        assert_eq!(container_map(padded, format(192_000, 2, 32, 32)), None);
        assert_eq!(container_map(padded, format(192_000, 2, 16, 16)), None);
    }

    #[test]
    fn packed_24_expands_to_padded_32() {
        let mut output = Vec::new();
        expand_24_in_32(&[0x56, 0x34, 0x12, 0x78, 0x56, 0x34], 2, &mut output);
        assert_eq!(output, vec![0, 0x56, 0x34, 0x12, 0, 0x78, 0x56, 0x34]);
    }

    #[test]
    fn padded_32_packs_to_packed_24() {
        let mut output = Vec::new();
        pack_32_to_24(&[0, 0x56, 0x34, 0x12, 0, 0x78, 0x56, 0x34], 2, &mut output);
        assert_eq!(output, vec![0x56, 0x34, 0x12, 0x78, 0x56, 0x34]);
    }

    #[test]
    fn slot_32_24_holds_valid_bits_high_and_pad_low() {
        let packed = [0x56u8, 0x34, 0x12];
        let mut expanded = Vec::new();
        expand_24_in_32(&packed, 1, &mut expanded);
        assert_eq!(expanded, vec![0x00, 0x56, 0x34, 0x12]);
        assert_eq!(i32::from_le_bytes([0x00, 0x56, 0x34, 0x12]), 0x12345600);
        let mut repacked = Vec::new();
        pack_32_to_24(&expanded, 1, &mut repacked);
        assert_eq!(repacked, vec![0x56, 0x34, 0x12]);
    }

    #[test]
    fn expand_then_pack_round_trips() {
        let input: Vec<u8> = (0..240).collect();
        let mut expanded = Vec::new();
        expand_24_in_32(&input, 2, &mut expanded);
        assert_eq!(expanded.len(), 320);
        let mut packed = Vec::new();
        pack_32_to_24(&expanded, 2, &mut packed);
        assert_eq!(packed, input);
    }

    #[test]
    fn partial_trailing_sample_is_dropped() {
        let mut expanded = Vec::new();
        expand_24_in_32(&[9; 7], 1, &mut expanded);
        assert_eq!(expanded.len(), 8);
        let mut packed = Vec::new();
        pack_32_to_24(&[7; 9], 1, &mut packed);
        assert_eq!(packed.len(), 6);
    }

    #[test]
    fn exclusive_192k_first_write_stays_in_bounds() {
        let source = format(192_000, 2, 24, 24);
        let device = format(192_000, 2, 32, 24);
        assert_eq!(
            container_map(source, device),
            Some(ContainerMap::Expand24in32)
        );
        let pcm = vec![0x11; 2048];
        let frames = pcm.len() / stride(source);
        assert_eq!(frames, 341);
        assert!(frames * stride(device) > pcm.len());
        let mut translated = Vec::new();
        expand_24_in_32(&pcm[..frames * stride(source)], 2, &mut translated);
        assert_eq!(translated.len(), frames * stride(device));
        assert_eq!(translated.len(), 2728);
    }

    #[test]
    fn exclusive_tries_polling_before_events() {
        let [(first, first_event), (second, second_event)] = exclusive_stream_modes(200_000);
        assert_eq!(
            first,
            StreamMode::PollingExclusive {
                buffer_duration_hns: 3_200_000,
                period_hns: 200_000,
            }
        );
        assert!(!first_event);
        assert_eq!(
            second,
            StreamMode::EventsExclusive {
                period_hns: 200_000
            }
        );
        assert!(second_event);
    }

    #[test]
    fn polling_wait_stays_below_one_chunk_at_192k() {
        let chunk_ms = 512u64 * 1000 / 192_000;
        assert!(poll_wait(192_000).as_millis() < chunk_ms.into());
        assert!(poll_wait(48_000) <= Duration::from_millis(5));
        assert!(poll_wait(192_000) < poll_wait(48_000));
    }

    #[test]
    fn the_exclusive_polling_buffer_spans_several_periods() {
        for period in [43_333i64, 100_000, 200_000] {
            let [(polling, _), _] = exclusive_stream_modes(period);
            let StreamMode::PollingExclusive {
                buffer_duration_hns,
                period_hns,
            } = polling
            else {
                panic!("esperava polling primeiro: {polling:?}");
            };
            assert_eq!(period_hns, period);
            assert_eq!(buffer_duration_hns, period * EXCLUSIVE_BUFFER_PERIODS);
            assert!(buffer_duration_hns > period);
        }
    }

    #[test]
    fn exclusive_polling_only_starts_once_the_device_buffer_is_full() {
        let buffer_frames = 4_096;
        let mut submitted = 0u64;
        for _ in 0..7 {
            let plan = plan_write(
                OutputMode::Exclusive,
                buffer_frames - submitted as usize,
                512,
                submitted,
                buffer_frames,
            );
            assert_eq!(plan.frames, 512);
            assert!(!plan.start, "começou com {submitted} de {buffer_frames}");
            submitted += plan.frames as u64;
        }
        let last = plan_write(
            OutputMode::Exclusive,
            buffer_frames - submitted as usize,
            512,
            submitted,
            buffer_frames,
        );
        assert_eq!(last.frames, 512);
        assert!(last.start);
        assert_eq!(submitted + last.frames as u64, buffer_frames as u64);
    }

    #[test]
    fn a_short_exclusive_chunk_fills_the_buffer_in_one_submit() {
        let plan = plan_write(OutputMode::Exclusive, 4_096, 8_192, 0, 4_096);
        assert_eq!(
            plan,
            WritePlan {
                frames: 4_096,
                start: true,
            }
        );
    }

    #[test]
    fn shared_starts_on_the_first_submit_without_a_prefill() {
        let plan = plan_write(OutputMode::Shared, 480, 512, 0, 4_096);
        assert_eq!(
            plan,
            WritePlan {
                frames: 480,
                start: true,
            }
        );
    }

    #[test]
    fn an_empty_submit_never_starts_the_stream() {
        for mode in [OutputMode::Exclusive, OutputMode::Shared] {
            assert_eq!(
                plan_write(mode, 0, 512, 0, 4_096),
                WritePlan {
                    frames: 0,
                    start: false,
                }
            );
            assert_eq!(
                plan_write(mode, 512, 0, 0, 4_096),
                WritePlan {
                    frames: 0,
                    start: false,
                }
            );
        }
    }

    #[test]
    fn padding_is_unreadable_only_in_exclusive_with_events() {
        assert!(!padding_is_measurable(OutputMode::Exclusive, true));
        assert!(padding_is_measurable(OutputMode::Exclusive, false));
        assert!(padding_is_measurable(OutputMode::Shared, true));
        assert!(padding_is_measurable(OutputMode::Shared, false));
    }

    #[test]
    #[ignore]
    fn exclusive_prefills_the_buffer_and_drains_without_the_timeout_on_hardware() {
        for source in [format(192_000, 2, 24, 24), format(48_000, 2, 24, 24)] {
            let Some(mut output) = hardware_exclusive(source) else {
                continue;
            };
            eprintln!(
                "{} Hz: evento {} buffer {} frames, mapa {:?}",
                source.sample_rate,
                output.event.is_some(),
                output.buffer_frames,
                output.map
            );
            let stride_bytes = stride(source);
            let chunk = vec![0u8; 512 * stride_bytes];
            let mut queued_at_start = None;
            let mut lowest_padding = u64::MAX;
            for _ in 0..600 {
                match output.write(&chunk) {
                    Ok(_) => {}
                    Err(error) => {
                        eprintln!("escrita indisponível nesta máquina: {error}");
                        return;
                    }
                }
                if output.started {
                    queued_at_start.get_or_insert(output.submitted);
                    if padding_is_measurable(output.mode, output.event.is_some()) {
                        lowest_padding = lowest_padding.min(output.padding());
                    }
                }
                if output.submitted >= u64::from(source.sample_rate) {
                    break;
                }
            }
            let queued_at_start = queued_at_start.expect("o stream nunca partiu");
            eprintln!(
                "{} Hz: Start com {queued_at_start} de {} frames, padding mínimo {lowest_padding}",
                source.sample_rate, output.buffer_frames
            );
            assert!(
                queued_at_start >= output.buffer_frames as u64,
                "Start com buffer pela metade: {queued_at_start} de {}",
                output.buffer_frames
            );
            let started = Instant::now();
            output.drain();
            let elapsed = started.elapsed();
            eprintln!(
                "{} Hz: drain em {}ms",
                source.sample_rate,
                elapsed.as_millis()
            );
            assert!(
                elapsed < DRAIN_TIMEOUT,
                "drain gastou o timeout inteiro: {elapsed:?}"
            );
        }
    }

    fn hardware_exclusive(source: PcmFormat) -> Option<WasapiOutput> {
        if let Err(error) = initialize_com() {
            eprintln!("COM indisponível nesta máquina: {error}");
            return None;
        }
        let enumerator = match DeviceEnumerator::new() {
            Ok(enumerator) => enumerator,
            Err(error) => {
                eprintln!("enumerador indisponível nesta máquina: {error}");
                return None;
            }
        };
        let (device, _) = match resolve_device(&enumerator, None) {
            Ok(resolved) => resolved,
            Err(error) => {
                eprintln!("sem dispositivo de saída nesta máquina: {error}");
                return None;
            }
        };
        match open_exclusive(&device, source, None) {
            Ok(output) => Some(output),
            Err(error) => {
                eprintln!(
                    "{} Hz exclusivo indisponível nesta máquina: {error}",
                    source.sample_rate
                );
                None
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

    #[test]
    #[ignore]
    fn exclusive_second_open_reports_busy_and_drop_releases_the_device() {
        let wanted = format(192_000, 2, 32, 24);
        if let Err(error) = initialize_com() {
            eprintln!("COM indisponível nesta máquina: {error}");
            return;
        }
        let enumerator = match DeviceEnumerator::new() {
            Ok(enumerator) => enumerator,
            Err(error) => {
                eprintln!("enumerador indisponível nesta máquina: {error}");
                return;
            }
        };
        let (device, _) = match resolve_device(&enumerator, None) {
            Ok(resolved) => resolved,
            Err(error) => {
                eprintln!("sem dispositivo de saída nesta máquina: {error}");
                return;
            }
        };
        let first = match open_exclusive(&device, wanted, None) {
            Ok(output) => output,
            Err(OutputError::FormatUnsupported(_)) => {
                eprintln!("dispositivo padrão não aceita 192k exclusivo");
                return;
            }
            Err(OutputError::Busy(_)) => {
                eprintln!("dispositivo ocupado: feche o app e rode de novo");
                return;
            }
            Err(error) => {
                eprintln!("abertura indisponível nesta máquina: {error}");
                return;
            }
        };
        assert!(matches!(
            open_exclusive(&device, wanted, None),
            Err(OutputError::Busy(_))
        ));
        drop(first);
        assert!(open_exclusive(&device, wanted, None).is_ok());
    }

    #[test]
    #[ignore]
    fn shared_192k_silence_write_advances_played_frames() {
        let wanted = format(192_000, 2, 24, 24);
        let mut factory = WasapiFactory;
        let mut output = match factory.open(wanted, None, OutputMode::Shared) {
            Ok(output) => output,
            Err(error) => {
                eprintln!("abertura shared indisponível nesta máquina: {error}");
                return;
            }
        };
        let stride_bytes = 6;
        let chunk = vec![0u8; 1_920 * stride_bytes];
        let frames = chunk.len() / stride_bytes;
        let mut written = 0;
        for _ in 0..200 {
            if written >= frames {
                break;
            }
            match output.write(&chunk[written * stride_bytes..]) {
                Ok(consumed) => written += consumed,
                Err(error) => {
                    eprintln!("escrita indisponível nesta máquina: {error}");
                    return;
                }
            }
        }
        assert_eq!(written, frames);
        if output.flush().is_err() {
            eprintln!("flush indisponível nesta máquina");
            return;
        }
        output.drain();
        assert!(output.played_frames() > 0);
    }
}
