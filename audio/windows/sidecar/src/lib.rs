#[cfg(windows)]
pub mod default;
#[cfg(windows)]
pub mod pipe;
#[cfg(windows)]
pub mod session;
#[cfg(windows)]
pub mod win;

#[cfg(windows)]
pub use default::{
    decide, follows_default, reopen_fallback, shared_recoverable, write_recovery, DefaultWatcher,
    DeviceAction, DeviceEvent, DeviceSelection,
};
#[cfg(windows)]
pub use pipe::{create_pipe, current_user_sid, pipe_name_for_sid};
#[cfg(windows)]
pub use session::{
    channel, serve, DomainError, DomainHandler, NullHandler, Peer, ProtocolVersion, ServerOptions,
    SessionCommand, SessionHandle, Snapshot, SnapshotError, SnapshotSource, SERVER_CAPABILITIES,
};
#[cfg(windows)]
pub use win::{list_devices, probe_exclusive_formats, WasapiFactory, WasapiOutput};
