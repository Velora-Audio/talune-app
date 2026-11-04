use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PcmFormat {
    pub sample_rate: u32,
    pub channels: u16,
    pub bits: u16,
    pub valid_bits: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    Exclusive,
    Shared,
}

impl OutputMode {
    pub fn from_exclusive(exclusive: bool) -> Self {
        if exclusive {
            OutputMode::Exclusive
        } else {
            OutputMode::Shared
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FallbackReason {
    DeviceNotFound,
    DeviceBusy,
    FormatUnsupported,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fallback {
    pub reason: FallbackReason,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputError {
    Disconnected(String),
    Busy(String),
    NotFound(String),
    FormatUnsupported(String),
    Other(String),
}

impl OutputError {
    pub fn message(&self) -> &str {
        match self {
            OutputError::Disconnected(message)
            | OutputError::Busy(message)
            | OutputError::NotFound(message)
            | OutputError::FormatUnsupported(message)
            | OutputError::Other(message) => message,
        }
    }
}

impl fmt::Display for OutputError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.message())
    }
}

impl std::error::Error for OutputError {}

pub trait Output {
    fn format(&self) -> PcmFormat;
    fn mode(&self) -> OutputMode;
    fn bit_perfect(&self) -> bool;
    fn device_id(&self) -> Option<String>;
    fn device_name(&self) -> Option<String>;
    fn fallback(&self) -> Option<Fallback>;
    fn write(&mut self, pcm: &[u8]) -> Result<usize, OutputError>;
    fn flush(&mut self) -> Result<(), OutputError>;
    fn played_frames(&self) -> u64;
    fn pause(&mut self) -> Result<(), OutputError>;
    fn resume(&mut self) -> Result<(), OutputError>;
    fn drain(&mut self);
}

pub trait OutputFactory: Send + 'static {
    fn open(
        &mut self,
        format: PcmFormat,
        device: Option<&str>,
        mode: OutputMode,
    ) -> Result<Box<dyn Output>, OutputError>;

    fn devices(&self) -> Result<Vec<DeviceInfo>, OutputError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclusive_flag_maps_to_output_mode() {
        assert_eq!(OutputMode::from_exclusive(true), OutputMode::Exclusive);
        assert_eq!(OutputMode::from_exclusive(false), OutputMode::Shared);
    }

    #[test]
    fn display_carries_the_output_message() {
        let error = OutputError::Busy("device em uso".to_string());
        assert_eq!(error.to_string(), "device em uso");
        assert_eq!(error.message(), "device em uso");
    }
}
