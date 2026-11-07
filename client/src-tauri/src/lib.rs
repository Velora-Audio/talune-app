mod commands;
mod engine;

use std::sync::Mutex;

include!("../commands.rs");

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(Mutex::new(commands::FakePlayer::default()));

    #[cfg(target_os = "macos")]
    let builder = builder.setup(|_app| {
        if !engine::fake_enabled() {
            if let Err(error) = engine::install_mac_engine() {
                eprintln!("talune-client: {}: {}", error.code, error.message);
            }
        }
        Ok(())
    });

    builder
        .invoke_handler(tauri::generate_handler![
            commands::client_info,
            commands::auth_status,
            commands::auth_login,
            commands::auth_complete,
            commands::auth_complete_colado,
            commands::auth_autorizar_embutido,
            commands::auth_cancelar_embutido,
            commands::auth_logout,
            commands::catalog_search,
            commands::catalog_home,
            commands::library_list,
            commands::queue_status,
            commands::queue_play,
            commands::queue_pause,
            commands::queue_next,
            commands::queue_previous,
            commands::queue_stop,
            commands::player_seek,
            commands::player_volume,
            commands::queue_track,
            commands::queue_shuffle,
            commands::queue_unshuffle,
            commands::repeat_set,
            commands::quality_set,
            commands::exclusive_set,
            commands::devices_list,
            commands::device_select,
            commands::queue_get,
            commands::queue_set
        ])
        .run(tauri::generate_context!())
        .expect("failed to run talune client");
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::COMMANDS;

    const CAPABILITY: &str = include_str!("../capabilities/main.json");

    fn declared() -> Vec<String> {
        COMMANDS
            .iter()
            .map(|command| format!("allow-{}", command.replace('_', "-")))
            .collect()
    }

    #[test]
    fn command_list_is_not_empty_and_has_no_duplicates() {
        let unique: BTreeSet<&str> = COMMANDS.iter().copied().collect();

        assert!(!COMMANDS.is_empty());
        assert_eq!(COMMANDS.len(), unique.len());
    }

    #[test]
    fn capability_grants_exactly_the_declared_commands() {
        let capability: serde_json::Value =
            serde_json::from_str(CAPABILITY).expect("capability is valid json");
        let permissions: Vec<&str> = capability["permissions"]
            .as_array()
            .expect("permissions is an array")
            .iter()
            .map(|value| value.as_str().expect("permission is a string"))
            .collect();

        assert_eq!(permissions, declared());
    }
}
