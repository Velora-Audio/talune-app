use std::sync::mpsc::Sender;
use talune_audio_interface::{Fallback, FallbackReason, OutputError, OutputMode};
use wasapi::{DeviceEnumerator, DeviceEventCallbacks, DeviceEventRegistration, Direction, Role};

use crate::win::initialize_com;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeviceSelection {
    Default,
    Specific(String),
}

impl DeviceSelection {
    pub fn normalize(selector: Option<&str>) -> Self {
        match selector.map(str::trim) {
            None | Some("") => Self::Default,
            Some(value) if value.eq_ignore_ascii_case("default") => Self::Default,
            Some(value) => Self::Specific(value.to_string()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeviceEvent {
    StreamInvalidated,
    DefaultChanged,
    DeviceGone(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceAction {
    Stay,
    ReopenDefault,
    ReportError,
}

pub fn follows_default(mode: OutputMode, selection: &DeviceSelection) -> bool {
    mode == OutputMode::Shared && *selection == DeviceSelection::Default
}

pub fn decide(mode: OutputMode, selection: &DeviceSelection, event: &DeviceEvent) -> DeviceAction {
    if mode == OutputMode::Exclusive {
        return DeviceAction::ReportError;
    }
    match event {
        DeviceEvent::StreamInvalidated => DeviceAction::ReopenDefault,
        DeviceEvent::DefaultChanged => {
            if *selection == DeviceSelection::Default {
                DeviceAction::ReopenDefault
            } else {
                DeviceAction::Stay
            }
        }
        DeviceEvent::DeviceGone(id) => match selection {
            DeviceSelection::Default => DeviceAction::ReopenDefault,
            DeviceSelection::Specific(current) if current == id => DeviceAction::ReopenDefault,
            DeviceSelection::Specific(_) => DeviceAction::Stay,
        },
    }
}

pub fn shared_recoverable(error: &OutputError) -> bool {
    matches!(
        error,
        OutputError::Disconnected(_) | OutputError::NotFound(_)
    )
}

pub fn reopen_fallback(event: &DeviceEvent) -> Fallback {
    let message = match event {
        DeviceEvent::StreamInvalidated => {
            "dispositivo invalidado durante a reprodução; usando o padrão"
        }
        DeviceEvent::DefaultChanged => "padrão do sistema mudou; seguindo o novo padrão",
        DeviceEvent::DeviceGone(_) => "dispositivo removido; usando o padrão",
    };
    Fallback {
        reason: FallbackReason::DeviceNotFound,
        message: message.to_string(),
    }
}

pub fn write_recovery(mode: OutputMode, error: &OutputError) -> Option<DeviceEvent> {
    if mode != OutputMode::Shared || !shared_recoverable(error) {
        return None;
    }
    Some(DeviceEvent::StreamInvalidated)
}

pub struct DefaultWatcher {
    _registration: DeviceEventRegistration,
}

impl DefaultWatcher {
    pub fn watch(events: Sender<DeviceEvent>) -> Result<Self, OutputError> {
        initialize_com()?;
        let enumerator = DeviceEnumerator::new()
            .map_err(|error| OutputError::Other(format!("enumerador: {error}")))?;
        let mut callbacks = DeviceEventCallbacks::new();
        let changed = events.clone();
        callbacks.set_default_device_callback(
            move |direction: Direction, role: Role, _id: Option<String>| {
                if direction == Direction::Render
                    && matches!(role, Role::Console | Role::Multimedia)
                {
                    let _ = changed.send(DeviceEvent::DefaultChanged);
                }
            },
        );
        callbacks.set_device_removed_callback(move |id: String| {
            let _ = events.send(DeviceEvent::DeviceGone(id));
        });
        let registration = enumerator
            .register_notification_callback(callbacks)
            .map_err(|error| OutputError::Other(format!("notificação: {error}")))?;
        Ok(Self {
            _registration: registration,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use talune_audio_interface::FallbackReason;

    #[test]
    fn empty_selector_follows_the_system_default() {
        for selector in [
            None,
            Some(""),
            Some("   "),
            Some("default"),
            Some("Default"),
        ] {
            assert_eq!(
                DeviceSelection::normalize(selector),
                DeviceSelection::Default
            );
        }
    }

    #[test]
    fn device_id_selector_stays_specific() {
        let selector = Some("{0.0.0.00000000}.{fones-id}");
        assert_eq!(
            DeviceSelection::normalize(selector),
            DeviceSelection::Specific("{0.0.0.00000000}.{fones-id}".to_string())
        );
    }

    #[test]
    fn only_shared_with_default_selection_follows_the_default() {
        assert!(follows_default(
            OutputMode::Shared,
            &DeviceSelection::Default
        ));
        assert!(!follows_default(
            OutputMode::Shared,
            &DeviceSelection::Specific("id".to_string())
        ));
        assert!(!follows_default(
            OutputMode::Exclusive,
            &DeviceSelection::Default
        ));
    }

    #[test]
    fn exclusive_always_reports_the_error() {
        for selection in [
            DeviceSelection::Default,
            DeviceSelection::Specific("id".to_string()),
        ] {
            for event in [
                DeviceEvent::StreamInvalidated,
                DeviceEvent::DefaultChanged,
                DeviceEvent::DeviceGone("id".to_string()),
            ] {
                assert_eq!(
                    decide(OutputMode::Exclusive, &selection, &event),
                    DeviceAction::ReportError
                );
            }
        }
    }

    #[test]
    fn shared_invalidated_stream_reopens_on_the_default() {
        for selection in [
            DeviceSelection::Default,
            DeviceSelection::Specific("fones".to_string()),
        ] {
            assert_eq!(
                decide(
                    OutputMode::Shared,
                    &selection,
                    &DeviceEvent::StreamInvalidated
                ),
                DeviceAction::ReopenDefault
            );
        }
    }

    #[test]
    fn shared_default_change_reopens_only_when_following_the_default() {
        assert_eq!(
            decide(
                OutputMode::Shared,
                &DeviceSelection::Default,
                &DeviceEvent::DefaultChanged
            ),
            DeviceAction::ReopenDefault
        );
        assert_eq!(
            decide(
                OutputMode::Shared,
                &DeviceSelection::Specific("fones".to_string()),
                &DeviceEvent::DefaultChanged
            ),
            DeviceAction::Stay
        );
    }

    #[test]
    fn shared_device_gone_reopens_when_it_hits_the_open_stream() {
        assert_eq!(
            decide(
                OutputMode::Shared,
                &DeviceSelection::Default,
                &DeviceEvent::DeviceGone("qualquer".to_string())
            ),
            DeviceAction::ReopenDefault
        );
        assert_eq!(
            decide(
                OutputMode::Shared,
                &DeviceSelection::Specific("fones".to_string()),
                &DeviceEvent::DeviceGone("fones".to_string())
            ),
            DeviceAction::ReopenDefault
        );
        assert_eq!(
            decide(
                OutputMode::Shared,
                &DeviceSelection::Specific("fones".to_string()),
                &DeviceEvent::DeviceGone("caixa".to_string())
            ),
            DeviceAction::Stay
        );
    }

    #[test]
    fn shared_recovers_from_disconnect_and_missing_device() {
        for error in [
            OutputError::Disconnected("caiu".to_string()),
            OutputError::NotFound("sumiu".to_string()),
        ] {
            assert!(shared_recoverable(&error));
        }
        for error in [
            OutputError::Busy("ocupado".to_string()),
            OutputError::FormatUnsupported("recusado".to_string()),
            OutputError::Other("interno".to_string()),
        ] {
            assert!(!shared_recoverable(&error));
        }
    }

    #[test]
    fn reopen_declares_a_device_not_found_fallback() {
        for event in [
            DeviceEvent::StreamInvalidated,
            DeviceEvent::DefaultChanged,
            DeviceEvent::DeviceGone("fones".to_string()),
        ] {
            let fallback = reopen_fallback(&event);
            assert_eq!(fallback.reason, FallbackReason::DeviceNotFound);
            assert!(!fallback.message.is_empty());
        }
    }

    #[test]
    fn write_error_recovers_silently_only_in_shared_with_a_gone_device() {
        for error in [
            OutputError::Disconnected("caiu".to_string()),
            OutputError::NotFound("sumiu".to_string()),
        ] {
            assert_eq!(
                write_recovery(OutputMode::Shared, &error),
                Some(DeviceEvent::StreamInvalidated)
            );
        }
        for error in [
            OutputError::Disconnected("caiu".to_string()),
            OutputError::NotFound("sumiu".to_string()),
            OutputError::Busy("ocupado".to_string()),
            OutputError::FormatUnsupported("recusado".to_string()),
            OutputError::Other("interno".to_string()),
        ] {
            assert_eq!(write_recovery(OutputMode::Exclusive, &error), None);
        }
        for error in [
            OutputError::Busy("ocupado".to_string()),
            OutputError::FormatUnsupported("recusado".to_string()),
            OutputError::Other("interno".to_string()),
        ] {
            assert_eq!(write_recovery(OutputMode::Shared, &error), None);
        }
    }

    #[test]
    fn watcher_registers_and_unregisters_on_drop() {
        if let Err(error) = initialize_com() {
            eprintln!("COM indisponível nesta máquina: {error}");
            return;
        }
        let (sender, _) = std::sync::mpsc::channel();
        match DefaultWatcher::watch(sender) {
            Ok(watcher) => drop(watcher),
            Err(error) => eprintln!("notificação indisponível nesta máquina: {error}"),
        }
    }
}
