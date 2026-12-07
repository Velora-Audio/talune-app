//! R5: todo comando Tauri é uma intenção mapeada para um método do wire,
//! exceto os comandos locais de janela, updater, aparência e trace.

use std::collections::{BTreeMap, BTreeSet};

use talune_protocol::methods;

use crate::COMMANDS;

const LOCAL_COMMANDS: &[&str] = &[
    "client_info",
    "accent_sistema",
    "auth_cancelar_embutido",
    "auth_abrir_navegador",
    "cache_tamanho",
    "janela_fechar_oculta_set",
    "janela_fechar_oculta_get",
    "updater_estado",
    "updater_verificar",
    "updater_baixar_instalar",
    "updater_instalar",
    "updater_reiniciar",
    "updater_adiar",
    "updater_auto_get",
    "updater_auto_set",
    "trace_ui",
];

const COMMAND_METHODS: &[(&str, &str)] = &[
    ("auth_status", methods::AUTH_STATUS),
    ("auth_login", methods::AUTH_LOGIN),
    ("auth_complete", methods::AUTH_COMPLETE),
    ("auth_complete_colado", methods::AUTH_COMPLETE),
    ("auth_autorizar_embutido", methods::AUTH_COMPLETE),
    ("auth_logout", methods::AUTH_LOGOUT),
    ("catalog_search", methods::SEARCH),
    ("catalog_suggest", methods::SUGGEST),
    ("catalog_home", methods::CATALOG_HOME),
    ("catalog_explore", methods::CATALOG_EXPLORE),
    ("library_query", methods::LIBRARY_QUERY),
    ("library_history", methods::LIBRARY_HISTORY),
    ("library_recent_albums", methods::LIBRARY_RECENT_ALBUMS),
    ("library_recents", methods::LIBRARY_RECENTS),
    ("library_stats", methods::LIBRARY_STATS),
    ("library_sync", methods::LIBRARY_SYNC),
    ("library_save", methods::LIBRARY_SAVE),
    ("library_remove", methods::LIBRARY_REMOVE),
    ("downloads_list", methods::DOWNLOADS_LIST),
    ("downloads_remove", methods::DOWNLOADS_REMOVE),
    ("queue_status", methods::STATUS),
    ("queue_play", methods::PLAY),
    ("queue_play_list", methods::PLAY),
    ("queue_play_shuffled", methods::PLAY),
    ("queue_play_scope", methods::PLAY),
    ("queue_pause", methods::PAUSE),
    ("queue_next", methods::NEXT),
    ("queue_previous", methods::PREVIOUS),
    ("queue_stop", methods::STOP),
    ("player_seek", methods::SEEK),
    ("player_volume", methods::VOLUME_SET),
    ("player_crossfade_set", methods::CROSSFADE_SET),
    ("player_crossfade_get", methods::CROSSFADE_GET),
    ("mute_set", methods::MUTE_SET),
    ("queue_track", methods::TRACK),
    ("queue_shuffle", methods::QUEUE_SHUFFLE),
    ("queue_unshuffle", methods::QUEUE_UNSHUFFLE),
    ("queue_skip_occurrence", methods::QUEUE_SKIP_OCCURRENCE),
    ("queue_restore", methods::QUEUE_RESTORE),
    ("queue_block_artist", methods::QUEUE_BLOCK_ARTIST),
    ("queue_unblock_artist", methods::QUEUE_UNBLOCK_ARTIST),
    ("repeat_set", methods::REPEAT_SET),
    ("quality_set", methods::QUALITY_SET),
    ("exclusive_set", methods::EXCLUSIVE_SET),
    ("devices_list", methods::DEVICES_LIST),
    ("device_select", methods::DEVICE_SELECT),
    ("queue_get", methods::QUEUE_GET),
    ("queue_set", methods::QUEUE_SET),
    ("catalog_album", methods::CATALOG_ALBUM),
    ("catalog_artist", methods::CATALOG_ARTIST),
    ("catalog_playlist", methods::CATALOG_PLAYLIST),
    ("catalog_more", methods::CATALOG_MORE),
    ("catalog_album_credits", methods::CATALOG_ALBUM_CREDITS),
    ("catalog_album_review", methods::CATALOG_ALBUM_REVIEW),
    ("catalog_artist_bio", methods::CATALOG_ARTIST_BIO),
    ("collection_mixes", methods::COLLECTION_MIXES),
    ("collection_feed", methods::COLLECTION_FEED),
    ("conta_get", methods::ACCOUNT_ME),
    ("playlist_create", methods::PLAYLIST_CREATE),
    ("playlist_update", methods::PLAYLIST_UPDATE),
    ("playlist_delete", methods::PLAYLIST_DELETE),
    ("playlist_add", methods::PLAYLIST_ADD),
    ("playlist_remove", methods::PLAYLIST_REMOVE),
    ("playlist_reorder", methods::PLAYLIST_REORDER),
    ("uploads_list", methods::UPLOADS_LIST),
    ("uploads_delete_release", methods::UPLOADS_DELETE_RELEASE),
    ("uploads_delete_track", methods::UPLOADS_DELETE_TRACK),
    ("activity_timeline", methods::ACTIVITY_TIMELINE),
    ("activity_top_artists", methods::ACTIVITY_TOP_ARTISTS),
    ("letra_get", methods::LYRICS),
    ("video_get", methods::VIDEO_GET),
    ("cache_limpar", methods::CACHE_CLEAR),
    ("cache_podar", methods::CACHE_PRUNE),
    ("cover_animated_get", methods::SETTINGS_GET),
    ("cover_animated_set", methods::SETTINGS_SET),
    ("scrobble_status", methods::SCROBBLE_STATUS),
    ("scrobble_login", methods::SCROBBLE_LOGIN),
    ("scrobble_complete", methods::SCROBBLE_COMPLETE),
    ("scrobble_logout", methods::SCROBBLE_LOGOUT),
    ("scrobble_enabled_get", methods::SETTINGS_GET),
    ("scrobble_enabled_set", methods::SETTINGS_SET),
    ("explicit_allow_get", methods::SETTINGS_GET),
    ("explicit_allow_set", methods::SETTINGS_SET),
    ("salvar_mais_tarde_listar", methods::COLLECTION_SAVE_LATER),
    // definir alterna ADD/REMOVE; o mapa registra a direção primária.
    ("salvar_mais_tarde_definir", methods::COLLECTION_SAVE_LATER_ADD),
    ("pastas_listar", methods::FOLDERS_LIST),
    ("pastas_criar", methods::FOLDERS_CREATE),
    ("pastas_apagar", methods::FOLDERS_DELETE),
    ("pastas_mover", methods::FOLDERS_MOVE),
    ("playlist_definir_capa", methods::PLAYLIST_COVER),
    ("uploads_criar_release", methods::UPLOADS_CREATE_RELEASE),
    ("uploads_criar_faixa", methods::UPLOADS_CREATE_TRACK),
];

#[test]
fn every_command_maps_to_exactly_one_method_or_is_local() {
    let mut mapped = BTreeMap::new();
    for (command, method) in COMMAND_METHODS {
        assert!(
            methods::ALL.contains(method),
            "comando {command} aponta para método fora do protocolo: {method}"
        );
        assert!(
            mapped.insert(*command, *method).is_none(),
            "comando repetido no mapa R5: {command}"
        );
    }

    let local: BTreeSet<&str> = LOCAL_COMMANDS.iter().copied().collect();
    assert_eq!(local.len(), LOCAL_COMMANDS.len(), "comando local repetido");

    for command in COMMANDS {
        let is_local = local.contains(command);
        let is_mapped = mapped.contains_key(command);
        assert!(
            is_local ^ is_mapped,
            "comando {command} precisa ser local ou ter exatamente um método"
        );
    }

    for command in mapped.keys().chain(local.iter()) {
        assert!(
            COMMANDS.contains(command),
            "mapa R5 cita comando que não existe: {command}"
        );
    }

    assert_eq!(
        mapped.len() + local.len(),
        COMMANDS.len(),
        "todo comando precisa estar no mapa R5"
    );
}

#[test]
fn request_literals_are_protocol_methods() {
    for (source, marker) in [
        (include_str!("commands/mod.rs"), "engine::request("),
        (include_str!("engine.rs"), "request("),
    ] {
        for method in literals_after(source, marker) {
            assert!(
                methods::ALL.contains(&method),
                "chamada a método fora do protocolo: {method}"
            );
        }
    }
}

fn literals_after<'a>(source: &'a str, marker: &str) -> Vec<&'a str> {
    let mut found = Vec::new();
    let mut rest = source;

    while let Some(position) = rest.find(marker) {
        rest = &rest[position + marker.len()..];
        let after = rest.trim_start();
        let Some(after_quote) = after.strip_prefix('"') else {
            continue;
        };
        let Some(end) = after_quote.find('"') else {
            continue;
        };
        found.push(&after_quote[..end]);
    }

    found
}
