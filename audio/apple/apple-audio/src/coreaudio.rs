use crate::format::{is_bit_perfect, select_physical, PhysicalFormat, Wanted};
use anyhow::{anyhow, Result};
use coreaudio::audio_unit::audio_format::{AudioFormat, LinearPcmFlags};
use coreaudio::audio_unit::macos_helpers::{
    audio_unit_from_device_id, get_audio_device_ids, get_audio_device_supports_scope,
    get_default_device_id, get_device_name, get_hogging_pid, get_supported_physical_stream_formats,
    set_device_physical_stream_format, set_device_sample_rate, toggle_hog_mode, AliveListener,
};
use coreaudio::audio_unit::render_callback::{self, data};
use coreaudio::audio_unit::{AudioUnit, Element, SampleFormat, Scope, StreamFormat};
use objc2_audio_toolbox::kAudioUnitProperty_StreamFormat;
use objc2_core_audio::{
    kAudioDevicePropertyDeviceUID, kAudioObjectPropertyElementMain,
    kAudioObjectPropertyScopeGlobal, AudioObjectGetPropertyData, AudioObjectPropertyAddress,
};
use objc2_core_foundation::{CFRetained, CFString};
use rtrb::{Consumer as RingConsumer, Producer as RingProducer, RingBuffer};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use talune_audio_interface::{
    DeviceInfo, Fallback, FallbackReason, Output, OutputError, OutputFactory, OutputMode, PcmFormat,
};

const BUFFER_SECONDS: usize = 2;
const FULL_WAIT: Duration = Duration::from_millis(2);
const DRAIN_TIMEOUT: Duration = Duration::from_secs(2);
const DEVICE_REMOVED: &str = "device removido";

#[derive(Clone, Copy)]
enum Kind {
    I16,
    I32,
}

enum Sink {
    I16(RingProducer<i16>),
    I32(RingProducer<i32>),
}

pub struct CoreAudioOutput {
    unit: AudioUnit,
    device_id: u32,
    device_uid: Option<String>,
    device_name: String,
    hogged: bool,
    kind: Kind,
    format: PcmFormat,
    sink: Sink,
    played: Arc<AtomicU64>,
    underruns: Arc<AtomicU64>,
    enqueued: u64,
    bit_perfect: bool,
    started: bool,
    fallback: Option<Fallback>,
    alive: Box<AliveListener>,
}

fn other(context: &str, error: impl std::fmt::Debug) -> OutputError {
    OutputError::Other(format!("{context}: {error:?}"))
}

impl CoreAudioOutput {
    pub fn open(
        format: PcmFormat,
        device: Option<&str>,
        mode: OutputMode,
    ) -> Result<Self, OutputError> {
        let device_id = match device {
            Some(selector) => resolve_device_id(selector)
                .map_err(|error| OutputError::NotFound(error.to_string()))?,
            None => get_default_device_id(false)
                .ok_or_else(|| OutputError::NotFound("default device indisponível".to_string()))?,
        };
        let device_name = get_device_name(device_id).unwrap_or_else(|_| "(sem nome)".to_string());
        let wanted = Wanted {
            sample_rate: format.sample_rate,
            channels: format.channels,
            valid_bits: format.valid_bits,
        };

        let mut hog = HogGuard::disarmed();
        let mut hogged = false;
        let mut bit_perfect = false;
        let mut fallback = None;
        if mode == OutputMode::Exclusive {
            if take_hog(device_id).map_err(|error| other("hog", error))? {
                hog.arm(device_id);
                hogged = true;
                match negotiate_physical(device_id, wanted) {
                    Ok(perfect) => bit_perfect = perfect,
                    Err(error) => {
                        hog.release();
                        hogged = false;
                        fallback = Some(Fallback {
                            reason: FallbackReason::FormatUnsupported,
                            message: error.to_string(),
                        });
                    }
                }
            } else {
                fallback = Some(Fallback {
                    reason: FallbackReason::DeviceBusy,
                    message: "device em uso exclusivo por outro processo".to_string(),
                });
            }
        }

        let mut alive = Box::new(AliveListener::new(device_id));
        alive
            .register()
            .map_err(|error| other("listener de device", error))?;

        let mut unit = audio_unit_from_device_id(device_id, false)
            .map_err(|error| other("audio unit", error))?;

        let kind = if format.bits <= 16 {
            Kind::I16
        } else {
            Kind::I32
        };
        let sample_format = match kind {
            Kind::I16 => SampleFormat::I16,
            Kind::I32 => SampleFormat::I32,
        };
        let stream_format = StreamFormat {
            sample_rate: f64::from(format.sample_rate),
            sample_format,
            flags: LinearPcmFlags::IS_SIGNED_INTEGER | LinearPcmFlags::IS_PACKED,
            channels: u32::from(format.channels),
        };
        unit.set_property(
            kAudioUnitProperty_StreamFormat,
            Scope::Input,
            Element::Output,
            Some(&stream_format.to_asbd()),
        )
        .map_err(|error| other("stream format", error))?;

        let capacity =
            (format.sample_rate as usize * usize::from(format.channels) * BUFFER_SECONDS).max(1024);
        let played = Arc::new(AtomicU64::new(0));
        let underruns = Arc::new(AtomicU64::new(0));
        let sink = match kind {
            Kind::I16 => {
                let (producer, mut consumer) = RingBuffer::<i16>::new(capacity);
                let played = played.clone();
                let underruns = underruns.clone();
                unit.set_render_callback(
                    move |args: render_callback::Args<data::Interleaved<i16>>| {
                        let filled = fill(args.data.buffer, &mut consumer);
                        played.fetch_add(filled as u64, Ordering::Relaxed);
                        if filled < args.data.buffer.len() {
                            underruns.fetch_add(1, Ordering::Relaxed);
                        }
                        Ok(())
                    },
                )
                .map_err(|error| other("callback", error))?;
                Sink::I16(producer)
            }
            Kind::I32 => {
                let (producer, mut consumer) = RingBuffer::<i32>::new(capacity);
                let played = played.clone();
                let underruns = underruns.clone();
                unit.set_render_callback(
                    move |args: render_callback::Args<data::Interleaved<i32>>| {
                        let filled = fill(args.data.buffer, &mut consumer);
                        played.fetch_add(filled as u64, Ordering::Relaxed);
                        if filled < args.data.buffer.len() {
                            underruns.fetch_add(1, Ordering::Relaxed);
                        }
                        Ok(())
                    },
                )
                .map_err(|error| other("callback", error))?;
                Sink::I32(producer)
            }
        };

        hog.disarm();
        Ok(Self {
            unit,
            device_id,
            device_uid: device_uid(device_id).ok(),
            device_name,
            hogged,
            kind,
            format,
            sink,
            played,
            underruns,
            enqueued: 0,
            bit_perfect,
            started: false,
            fallback,
            alive,
        })
    }

    pub fn underruns(&self) -> u64 {
        self.underruns.load(Ordering::Relaxed)
    }

    pub fn is_alive(&self) -> bool {
        self.alive.is_alive()
    }

    fn channels(&self) -> usize {
        usize::from(self.format.channels.max(1))
    }

    fn start(&mut self) -> Result<(), OutputError> {
        if !self.started {
            self.unit.start().map_err(|error| other("start", error))?;
            self.started = true;
        }
        Ok(())
    }

    fn stop_and_release(&mut self) {
        let _ = self.unit.stop();
        self.started = false;
        if self.hogged {
            release_hog(self.device_id);
            self.hogged = false;
        }
    }
}

impl Output for CoreAudioOutput {
    fn format(&self) -> PcmFormat {
        self.format
    }

    fn mode(&self) -> OutputMode {
        OutputMode::from_exclusive(self.hogged)
    }

    fn bit_perfect(&self) -> bool {
        self.bit_perfect
    }

    fn device_id(&self) -> Option<String> {
        self.device_uid
            .clone()
            .or_else(|| Some(self.device_id.to_string()))
    }

    fn device_name(&self) -> Option<String> {
        Some(self.device_name.clone())
    }

    fn fallback(&self) -> Option<Fallback> {
        self.fallback.clone()
    }

    fn write(&mut self, pcm: &[u8]) -> Result<usize, OutputError> {
        if !self.alive.is_alive() {
            return Err(OutputError::Disconnected(DEVICE_REMOVED.to_string()));
        }
        let channels = self.channels();
        let sample_bytes = usize::from(self.format.bits / 8);
        let frame_bytes = sample_bytes * channels;
        let slots = match &self.sink {
            Sink::I16(producer) => producer.slots(),
            Sink::I32(producer) => producer.slots(),
        };
        let frames = (pcm.len() / frame_bytes).min(slots / channels);
        if frames == 0 {
            std::thread::sleep(FULL_WAIT);
            return Ok(0);
        }
        let bytes = &pcm[..frames * frame_bytes];
        match (&mut self.sink, self.kind) {
            (Sink::I16(producer), Kind::I16) => {
                for sample in bytes.as_chunks::<2>().0 {
                    if producer.push(i16::from_le_bytes(*sample)).is_err() {
                        break;
                    }
                }
            }
            (Sink::I32(producer), Kind::I32) => {
                for sample in bytes.as_chunks::<4>().0 {
                    if producer.push(i32::from_le_bytes(*sample)).is_err() {
                        break;
                    }
                }
            }
            _ => return Err(OutputError::Other("sink inválido".to_string())),
        }
        self.enqueued += (frames * channels) as u64;
        self.start()?;
        Ok(frames)
    }

    fn flush(&mut self) -> Result<(), OutputError> {
        Ok(())
    }

    fn played_frames(&self) -> u64 {
        self.played.load(Ordering::Relaxed) / self.channels() as u64
    }

    fn pause(&mut self) -> Result<(), OutputError> {
        if self.started {
            self.unit.stop().map_err(|error| other("pause", error))?;
            self.started = false;
        }
        Ok(())
    }

    fn resume(&mut self) -> Result<(), OutputError> {
        self.start()
    }

    fn drain(&mut self) {
        let deadline = Instant::now() + DRAIN_TIMEOUT;
        while self.started
            && self.alive.is_alive()
            && self.played.load(Ordering::Relaxed) < self.enqueued
            && Instant::now() < deadline
        {
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for CoreAudioOutput {
    fn drop(&mut self) {
        self.stop_and_release();
    }
}

pub struct CoreAudioFactory;

impl OutputFactory for CoreAudioFactory {
    fn open(
        &mut self,
        format: PcmFormat,
        device: Option<&str>,
        mode: OutputMode,
    ) -> Result<Box<dyn Output>, OutputError> {
        Ok(Box::new(CoreAudioOutput::open(format, device, mode)?))
    }

    fn devices(&self) -> Result<Vec<DeviceInfo>, OutputError> {
        list_devices().map_err(|error| OutputError::Other(error.to_string()))
    }
}

fn fill<T: Copy + Default>(out: &mut [T], consumer: &mut RingConsumer<T>) -> usize {
    let wanted = consumer.slots().min(out.len());
    let mut filled = 0;
    if let Ok(chunk) = consumer.read_chunk(wanted) {
        let (first, second) = chunk.as_slices();
        out[..first.len()].copy_from_slice(first);
        out[first.len()..first.len() + second.len()].copy_from_slice(second);
        filled = first.len() + second.len();
        chunk.commit_all();
    }
    out[filled..].fill(T::default());
    filled
}

fn take_hog(device_id: u32) -> Result<bool> {
    let ours = std::process::id() as i32;
    let pid = get_hogging_pid(device_id).map_err(|error| anyhow!("hog pid: {:?}", error))?;
    if pid == ours {
        return Ok(true);
    }
    if pid != -1 {
        return Ok(false);
    }
    let pid = toggle_hog_mode(device_id).map_err(|error| anyhow!("hog: {:?}", error))?;
    Ok(pid == ours)
}

fn release_hog(device_id: u32) {
    let ours = std::process::id() as i32;
    if get_hogging_pid(device_id).is_ok_and(|pid| pid == ours) {
        let _ = toggle_hog_mode(device_id);
    }
}

struct HogGuard {
    device_id: Option<u32>,
}

impl HogGuard {
    fn disarmed() -> Self {
        Self { device_id: None }
    }

    fn arm(&mut self, device_id: u32) {
        self.device_id = Some(device_id);
    }

    fn release(&mut self) {
        if let Some(device_id) = self.device_id.take() {
            release_hog(device_id);
        }
    }

    fn disarm(&mut self) {
        self.device_id = None;
    }
}

impl Drop for HogGuard {
    fn drop(&mut self) {
        self.release();
    }
}

fn negotiate_physical(device_id: u32, wanted: Wanted) -> Result<bool> {
    let ranged = get_supported_physical_stream_formats(device_id)
        .map_err(|error| anyhow!("formatos físicos: {:?}", error))?;
    let formats: Vec<PhysicalFormat> = ranged
        .iter()
        .map(|description| {
            let integer = matches!(
                AudioFormat::from_format_and_flag(
                    description.mFormat.mFormatID,
                    Some(description.mFormat.mFormatFlags),
                ),
                Some(AudioFormat::LinearPCM(flags))
                    if flags.contains(LinearPcmFlags::IS_SIGNED_INTEGER)
                        && !flags.contains(LinearPcmFlags::IS_FLOAT)
            );
            PhysicalFormat {
                min_rate: description.mSampleRateRange.mMinimum,
                max_rate: description.mSampleRateRange.mMaximum,
                channels: description.mFormat.mChannelsPerFrame,
                bits: description.mFormat.mBitsPerChannel,
                integer,
            }
        })
        .collect();
    let index = select_physical(&formats, wanted).ok_or_else(|| {
        anyhow!(
            "nenhum formato físico inteiro para {} Hz / {} bits",
            wanted.sample_rate,
            wanted.valid_bits
        )
    })?;
    set_device_sample_rate(device_id, f64::from(wanted.sample_rate))
        .map_err(|error| anyhow!("sample rate: {:?}", error))?;
    let mut physical = ranged[index].mFormat;
    physical.mSampleRate = f64::from(wanted.sample_rate);
    set_device_physical_stream_format(device_id, physical)
        .map_err(|error| anyhow!("physical format: {:?}", error))?;
    Ok(is_bit_perfect(&formats[index], wanted, true))
}

pub fn list_devices() -> Result<Vec<DeviceInfo>> {
    let ids = output_device_ids()?;
    let default = get_default_device_id(false);
    let mut devices = Vec::new();
    for id in ids {
        if let Ok(name) = get_device_name(id) {
            devices.push(DeviceInfo {
                id: device_uid(id).unwrap_or_else(|_| id.to_string()),
                name,
                is_default: default == Some(id),
            });
        }
    }
    Ok(devices)
}

fn output_device_ids() -> Result<Vec<u32>> {
    let ids = get_audio_device_ids().map_err(|error| anyhow!("devices: {:?}", error))?;
    Ok(ids
        .into_iter()
        .filter(|id| get_audio_device_supports_scope(*id, Scope::Output).unwrap_or(false))
        .collect())
}

fn device_uid(device_id: u32) -> Result<String> {
    let address = AudioObjectPropertyAddress {
        mSelector: kAudioDevicePropertyDeviceUID,
        mScope: kAudioObjectPropertyScopeGlobal,
        mElement: kAudioObjectPropertyElementMain,
    };
    let mut uid: *const CFString = std::ptr::null();
    let size = std::mem::size_of::<*const CFString>() as u32;
    let status = unsafe {
        AudioObjectGetPropertyData(
            device_id,
            NonNull::from(&address),
            0,
            std::ptr::null(),
            NonNull::from(&size),
            NonNull::from(&mut uid).cast(),
        )
    };
    if status != 0 {
        return Err(anyhow!("uid: OSStatus {status}"));
    }
    let uid = NonNull::new(uid as *mut CFString).ok_or_else(|| anyhow!("uid vazio"))?;
    let uid = unsafe { CFRetained::from_raw(uid) };
    Ok(uid.to_string())
}

fn resolve_device_id(selector: &str) -> Result<u32> {
    let ids = output_device_ids()?;
    if let Some(id) = ids
        .iter()
        .copied()
        .find(|id| device_uid(*id).is_ok_and(|uid| uid == selector))
    {
        return Ok(id);
    }
    if let Ok(id) = selector.parse::<u32>() {
        if ids.contains(&id) {
            return Ok(id);
        }
    }
    ids.into_iter()
        .find(|id| get_device_name(*id).is_ok_and(|name| name == selector))
        .ok_or_else(|| anyhow!("dispositivo não encontrado: {selector}"))
}

#[cfg(test)]
mod tests {
    use super::fill;
    use super::HogGuard;
    use rtrb::RingBuffer;

    #[test]
    fn disarmed_hog_guard_drops_without_touching_the_device() {
        let mut guard = HogGuard::disarmed();
        guard.release();
    }

    #[test]
    fn disarmed_hog_guard_after_transfer_never_releases() {
        let mut guard = HogGuard::disarmed();
        guard.arm(0);
        guard.disarm();
    }

    #[test]
    fn fill_copies_available_samples_and_pads_with_silence() {
        let (mut producer, mut consumer) = RingBuffer::<i32>::new(8);
        for value in 1..=3 {
            producer.push(value).unwrap();
        }
        let mut out = [9; 5];
        assert_eq!(fill(&mut out, &mut consumer), 3);
        assert_eq!(out, [1, 2, 3, 0, 0]);
        assert_eq!(consumer.slots(), 0);
    }

    #[test]
    fn fill_on_empty_ring_renders_silence_and_counts_nothing() {
        let (_producer, mut consumer) = RingBuffer::<i16>::new(4);
        let mut out = [7i16; 4];
        assert_eq!(fill(&mut out, &mut consumer), 0);
        assert_eq!(out, [0; 4]);
    }

    #[test]
    fn fill_reads_across_the_ring_wrap() {
        let (mut producer, mut consumer) = RingBuffer::<i16>::new(4);
        for value in 1..=4 {
            producer.push(value).unwrap();
        }
        let mut first = [0i16; 3];
        assert_eq!(fill(&mut first, &mut consumer), 3);
        for value in 5..=7 {
            producer.push(value).unwrap();
        }
        let mut out = [0i16; 4];
        assert_eq!(fill(&mut out, &mut consumer), 4);
        assert_eq!(out, [4, 5, 6, 7]);
    }

    #[test]
    fn fill_leaves_extra_samples_in_the_ring() {
        let (mut producer, mut consumer) = RingBuffer::<i32>::new(8);
        for value in 1..=6 {
            producer.push(value).unwrap();
        }
        let mut out = [0; 4];
        assert_eq!(fill(&mut out, &mut consumer), 4);
        assert_eq!(consumer.slots(), 2);
    }
}
