#[cfg(windows)]
pub mod pipe;
#[cfg(windows)]
pub mod win;

#[cfg(windows)]
pub use pipe::{create_pipe, current_user_sid, pipe_name_for_sid};
#[cfg(windows)]
pub use win::{list_devices, WasapiFactory, WasapiOutput};
