mod accent;
mod capas;
mod commands;
mod engine;
mod janela;
mod links;
mod trace;
#[cfg(desktop)]
mod tray;
mod updater;

#[cfg(test)]
mod r5;

use std::sync::Mutex;

use tauri::{Emitter, Listener, Manager, WebviewWindow};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_window_state::StateFlags;

include!("../commands.rs");

const JANELA_PRINCIPAL: &str = "main";
const ARQUIVO_ESTADO_JANELA: &str = "window-state.json";
const FRACAO_AREA_UTIL: f64 = 0.85;
const EVENTO_LINK: &str = "talune://link";
const EVENTO_PRONTO: &str = "talune://pronto";

#[derive(Default)]
struct EstadoLink {
    pronto: bool,
    pendente: Option<String>,
}

impl EstadoLink {
    fn receber(&mut self, rota: String) -> Option<String> {
        if self.pronto {
            Some(rota)
        } else {
            self.pendente = Some(rota);
            None
        }
    }

    fn marcar_pronto(&mut self) -> Option<String> {
        self.pronto = true;
        self.pendente.take()
    }
}

fn tratar_links(app: &tauri::AppHandle, links: impl IntoIterator<Item = String>) {
    let Some(rota) = links
        .into_iter()
        .find_map(|link| links::rota_do_link(&link))
    else {
        return;
    };
    reexibir_janela(app);
    let estado = app.state::<Mutex<EstadoLink>>();
    let entrega = estado
        .lock()
        .unwrap_or_else(|erro| erro.into_inner())
        .receber(rota);
    if let Some(rota) = entrega {
        let _ = app.emit(EVENTO_LINK, rota);
    }
}

fn entregar_pendente(app: &tauri::AppHandle) {
    let estado = app.state::<Mutex<EstadoLink>>();
    let entrega = estado
        .lock()
        .unwrap_or_else(|erro| erro.into_inner())
        .marcar_pronto();
    if let Some(rota) = entrega {
        let _ = app.emit(EVENTO_LINK, rota);
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct Retangulo {
    x: i32,
    y: i32,
    largura: u32,
    altura: u32,
}

fn retangulo_inicial(area: Retangulo, fracao: f64) -> Retangulo {
    let largura = (f64::from(area.largura) * fracao).round() as u32;
    let altura = (f64::from(area.altura) * fracao).round() as u32;
    Retangulo {
        x: area.x + ((area.largura - largura) / 2) as i32,
        y: area.y + ((area.altura - altura) / 2) as i32,
        largura,
        altura,
    }
}

const LARGURA_MAXIMA_INICIAL: u32 = 1280;
const ALTURA_MAXIMA_INICIAL: u32 = 800;

fn retangulo_confortavel(area: Retangulo, fracao: f64, escala: f64) -> Retangulo {
    let base = retangulo_inicial(area, fracao);
    let em_pixels = |pontos: u32| (f64::from(pontos) * escala).round() as u32;
    let largura = base.largura.min(em_pixels(LARGURA_MAXIMA_INICIAL));
    let altura = base.altura.min(em_pixels(ALTURA_MAXIMA_INICIAL));
    Retangulo {
        x: area.x + ((area.largura - largura) / 2) as i32,
        y: area.y + ((area.altura - altura) / 2) as i32,
        largura,
        altura,
    }
}

fn aplicar_tamanho_inicial(janela: &WebviewWindow) {
    let Ok(Some(monitor)) = janela.current_monitor() else {
        return;
    };
    let area = monitor.work_area();
    let alvo = retangulo_confortavel(
        Retangulo {
            x: area.position.x,
            y: area.position.y,
            largura: area.size.width,
            altura: area.size.height,
        },
        FRACAO_AREA_UTIL,
        monitor.scale_factor(),
    );
    let _ = janela.set_size(tauri::PhysicalSize::new(alvo.largura, alvo.altura));
    let _ = janela.set_position(tauri::PhysicalPosition::new(alvo.x, alvo.y));
}

fn sem_estado_salvo(app: &tauri::App) -> bool {
    app.path()
        .app_config_dir()
        .map(|pasta| !pasta.join(ARQUIVO_ESTADO_JANELA).exists())
        .unwrap_or(true)
}

#[cfg(test)]
fn major_da_versao(saida: &str) -> Option<u32> {
    saida.split('.').next()?.trim().parse().ok()
}

fn aplicar_efeito_nativo(janela: &WebviewWindow) -> Option<&'static str> {
    efeito_nativo(janela)
}

#[cfg(windows)]
fn efeito_nativo(janela: &WebviewWindow) -> Option<&'static str> {
    match janela.set_effects(
        tauri::window::EffectsBuilder::new()
            .effect(tauri::window::Effect::MicaDark)
            .build(),
    ) {
        Ok(()) => Some("mica"),
        Err(error) => {
            eprintln!("talune-client: set_effects: {error}");
            None
        }
    }
}

#[cfg(target_os = "macos")]
fn efeito_nativo(janela: &WebviewWindow) -> Option<&'static str> {
    use objc2_app_kit::{NSColor, NSWindow};
    match janela.ns_window() {
        Ok(ptr) => {
            let ns_window = unsafe { &*(ptr as *mut NSWindow) };
            let bg_color = NSColor::windowBackgroundColor();
            ns_window.setBackgroundColor(Some(&bg_color));
            Some("macos-tint")
        }
        Err(error) => {
            eprintln!("talune-client: ns_window: {error}");
            None
        }
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
fn efeito_nativo(janela: &WebviewWindow) -> Option<&'static str> {
    let _ = janela;
    None
}

#[cfg(target_os = "macos")]
fn ocultar_janela(janela: &tauri::Window) {
    if janela.is_fullscreen().unwrap_or(false) {
        let _ = janela.set_fullscreen(false);
    }
    let _ = janela.hide();
}

fn publicar_accent(app: &tauri::AppHandle) {
    let publicado = app.state::<Mutex<accent::AccentPublicado>>();
    let valor = {
        let mut estado = publicado.lock().unwrap_or_else(|erro| erro.into_inner());
        if !estado.atualizar(accent::accent_atual()) {
            return;
        }
        estado.valor()
    };
    let _ = app.emit(accent::EVENTO, valor);
}

fn reexibir_janela(app: &tauri::AppHandle) {
    if let Some(janela) = app.get_webview_window(JANELA_PRINCIPAL) {
        let _ = janela.unminimize();
        let _ = janela.show();
        let _ = janela.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    trace::init();

    let estado_janela =
        StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED | StateFlags::FULLSCREEN;

    let builder = tauri::Builder::default();

    #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
        reexibir_janela(app);
    }));

    let builder = builder
        .register_asynchronous_uri_scheme_protocol(
            capas::ESQUEMA,
            |_contexto, requisicao, responder| {
                tauri::async_runtime::spawn(async move {
                    responder.respond(capas::atender(requisicao).await);
                });
            },
        )
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_filename(ARQUIVO_ESTADO_JANELA)
                .with_state_flags(estado_janela)
                .build(),
        )
        .manage(Mutex::new(commands::FakePlayer::default()))
        .manage(Mutex::new(EstadoLink::default()))
        .manage(Mutex::new(accent::AccentPublicado::default()))
        .manage(commands::FecharOcultaJanela(Mutex::new(false)))
        .manage(commands::MaterialAplicado(Mutex::new(None)))
        .manage(updater::UpdaterCentro::padrao());

    let builder = builder.setup(|app| {
        let primeira_abertura = sem_estado_salvo(app);
        commands::restaurar_fechar_oculta(app.handle());
        publicar_accent(app.handle());
        updater::restaurar_preferencia(app.handle());

        #[cfg(desktop)]
        if let Err(error) = tray::montar(app.handle()) {
            eprintln!("talune-client: tray: {error}");
        }

        let ciclo = app.handle().clone();
        tauri::async_runtime::spawn(async move {
            updater::ciclo_periodico(ciclo).await;
        });

        #[cfg(any(target_os = "linux", all(debug_assertions, windows)))]
        if let Err(error) = app.deep_link().register_all() {
            eprintln!("talune-client: deep link: {}", error);
        }

        let manipulador = app.handle().clone();
        app.deep_link().on_open_url(move |evento| {
            tratar_links(
                &manipulador,
                evento.urls().iter().map(|url| url.to_string()),
            );
        });

        let manipulador = app.handle().clone();
        app.listen(EVENTO_PRONTO, move |_| entregar_pendente(&manipulador));

        if let Some(janela) = app.get_webview_window(JANELA_PRINCIPAL) {
            #[cfg(windows)]
            if let Err(error) = janela.set_decorations(false) {
                eprintln!("talune-client: set_decorations: {}", error);
            }

            if let Some(material) = aplicar_efeito_nativo(&janela) {
                let estado = app.state::<commands::MaterialAplicado>();
                *estado.0.lock().unwrap_or_else(|erro| erro.into_inner()) = Some(material);
            }

            if primeira_abertura {
                aplicar_tamanho_inicial(&janela);
            }

            let _ = janela.show();
        }

        if let Ok(Some(urls)) = app.deep_link().get_current() {
            tratar_links(app.handle(), urls.iter().map(|url| url.to_string()));
        }

        #[cfg(target_os = "macos")]
        {
            if !engine::fake_enabled() {
                match engine::install_mac_engine() {
                    Ok(()) => engine::spawn_mac_bridge(app.handle().clone()),
                    Err(error) => {
                        eprintln!("talune-client: {}: {}", error.code, error.message)
                    }
                }
            }
        }

        #[cfg(windows)]
        {
            engine::assign_windows_job();
            if !engine::fake_enabled() {
                engine::ensure_event_loop(app.handle().clone());
            }
        }

        #[cfg(target_os = "linux")]
        {
            if !engine::fake_enabled() {
                engine::ensure_event_loop(app.handle().clone());
            }
        }

        Ok(())
    });

    let builder = builder.on_window_event(|janela, evento| {
        if let tauri::WindowEvent::Focused(true) = evento {
            if janela.label() == JANELA_PRINCIPAL {
                publicar_accent(janela.app_handle());
            }
        }

        #[cfg(target_os = "macos")]
        if let tauri::WindowEvent::CloseRequested { api, .. } = evento {
            if janela.label() == JANELA_PRINCIPAL {
                api.prevent_close();
                ocultar_janela(janela);
            }
        }

        #[cfg(any(windows, target_os = "linux"))]
        if let tauri::WindowEvent::CloseRequested { api, .. } = evento {
            let estado = janela.app_handle().state::<commands::FecharOcultaJanela>();
            let oculta = *estado.0.lock().unwrap_or_else(|erro| erro.into_inner());
            if commands::deve_ocultar_janela(janela.label(), oculta) {
                api.prevent_close();
                let _ = janela.hide();
            }
        }

        #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
        let _ = (janela, evento);
    });

    builder
        .invoke_handler(tauri::generate_handler![
            commands::client_info,
            commands::accent_sistema,
            commands::auth_status,
            commands::auth_login,
            commands::auth_complete,
            commands::auth_complete_colado,
            commands::auth_autorizar_embutido,
            commands::auth_cancelar_embutido,
            commands::auth_abrir_navegador,
            commands::auth_logout,
            commands::cache_tamanho,
            commands::cache_limpar,
            commands::cache_podar,
            commands::catalog_search,
            commands::catalog_suggest,
            commands::catalog_home,
            commands::catalog_explore,
            commands::library_query,
            commands::library_history,
            commands::library_recent_albums,
            commands::library_recents,
            commands::library_stats,
            commands::library_sync,
            commands::library_save,
            commands::library_remove,
            commands::downloads_list,
            commands::downloads_remove,
            commands::queue_status,
            commands::queue_play,
            commands::queue_play_list,
            commands::queue_play_shuffled,
            commands::queue_play_scope,
            commands::queue_pause,
            commands::queue_next,
            commands::queue_previous,
            commands::queue_stop,
            commands::player_seek,
            commands::player_volume,
            commands::player_crossfade_set,
            commands::player_crossfade_get,
            commands::mute_set,
            commands::queue_track,
            commands::queue_shuffle,
            commands::queue_unshuffle,
            commands::queue_skip_occurrence,
            commands::queue_restore,
            commands::queue_block_artist,
            commands::queue_unblock_artist,
            commands::repeat_set,
            commands::quality_set,
            commands::exclusive_set,
            commands::devices_list,
            commands::device_select,
            commands::queue_get,
            commands::queue_set,
            commands::catalog_album,
            commands::catalog_artist,
            commands::catalog_playlist,
            commands::catalog_more,
            commands::catalog_album_credits,
            commands::catalog_album_review,
            commands::catalog_artist_bio,
            commands::collection_mixes,
            commands::collection_feed,
            commands::conta_get,
            commands::letra_get,
            commands::video_get,
            commands::playlist_create,
            commands::playlist_update,
            commands::playlist_delete,
            commands::playlist_add,
            commands::playlist_remove,
            commands::playlist_reorder,
            commands::uploads_list,
            commands::uploads_delete_release,
            commands::uploads_delete_track,
            commands::activity_timeline,
            commands::activity_top_artists,
            commands::cover_animated_get,
            commands::cover_animated_set,
            commands::scrobble_status,
            commands::scrobble_login,
            commands::scrobble_complete,
            commands::scrobble_logout,
            commands::scrobble_enabled_get,
            commands::scrobble_enabled_set,
            commands::explicit_allow_get,
            commands::explicit_allow_set,
            commands::janela_fechar_oculta_set,
            commands::janela_fechar_oculta_get,
            commands::updater_estado,
            commands::updater_verificar,
            commands::updater_baixar_instalar,
            commands::updater_instalar,
            commands::updater_reiniciar,
            commands::updater_adiar,
            commands::updater_auto_get,
            commands::updater_auto_set,
            commands::trace_ui,
            commands::salvar_mais_tarde_listar,
            commands::salvar_mais_tarde_definir,
            commands::pastas_listar,
            commands::pastas_criar,
            commands::pastas_apagar,
            commands::pastas_mover,
            commands::playlist_definir_capa,
            commands::uploads_criar_release,
            commands::uploads_criar_faixa
        ])
        .build(tauri::generate_context!())
        .expect("failed to build talune client")
        .run(|app, evento| {
            if let tauri::RunEvent::Exit = evento {
                engine::shutdown_engine();
            }

            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen {
                has_visible_windows: false,
                ..
            } = evento
            {
                reexibir_janela(app);
            }

            #[cfg(not(target_os = "macos"))]
            let _ = (app, evento);
        });
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::{
        major_da_versao, retangulo_confortavel, retangulo_inicial, EstadoLink, Retangulo, COMMANDS,
    };

    const CAPABILITY: &str = include_str!("../capabilities/main.json");
    const WINDOW_CAPABILITY: &str = include_str!("../capabilities/window.json");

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

    #[test]
    fn every_registered_handler_is_a_declared_command() {
        let source = include_str!("lib.rs");
        let macro_name = "generate_handler![";
        let start = source.find(macro_name).expect("handler macro present") + macro_name.len();
        let end = start + source[start..].find(']').expect("handler macro closes");
        let registered: BTreeSet<&str> = source[start..end]
            .split(',')
            .filter_map(|entry| entry.trim().strip_prefix("commands::"))
            .collect();
        let declared: BTreeSet<&str> = COMMANDS.iter().copied().collect();

        assert_eq!(registered, declared);
    }

    #[test]
    fn window_capability_grants_only_core_permissions() {
        let capability: serde_json::Value =
            serde_json::from_str(WINDOW_CAPABILITY).expect("window capability is valid json");
        let permissions = capability["permissions"]
            .as_array()
            .expect("permissions is an array");

        assert_eq!(capability["identifier"], "window");
        assert!(!permissions.is_empty());
        for permission in permissions {
            let nome = permission.as_str().expect("permission is a string");
            assert!(nome.starts_with("core:"), "permissao fora de core: {nome}");
        }
    }

    #[test]
    fn initial_window_takes_85_percent_of_the_work_area_centered() {
        let alvo = retangulo_inicial(
            Retangulo {
                x: 0,
                y: 25,
                largura: 2000,
                altura: 1000,
            },
            0.85,
        );

        assert_eq!(
            alvo,
            Retangulo {
                x: 150,
                y: 100,
                largura: 1700,
                altura: 850,
            }
        );
    }

    #[test]
    fn initial_window_keeps_the_monitor_offset() {
        let alvo = retangulo_inicial(
            Retangulo {
                x: -1920,
                y: 0,
                largura: 1920,
                altura: 1080,
            },
            0.85,
        );

        assert_eq!(alvo.x, -1920 + 144);
        assert_eq!(alvo.largura, 1632);
    }

    #[test]
    fn comfortable_window_caps_at_1280_by_800_points_on_a_1x_monitor() {
        let alvo = retangulo_confortavel(
            Retangulo {
                x: 0,
                y: 0,
                largura: 2560,
                altura: 1440,
            },
            0.85,
            1.0,
        );

        assert_eq!(
            alvo,
            Retangulo {
                x: 640,
                y: 320,
                largura: 1280,
                altura: 800,
            }
        );
    }

    #[test]
    fn comfortable_window_caps_in_points_not_pixels_on_a_retina_monitor() {
        let alvo = retangulo_confortavel(
            Retangulo {
                x: 0,
                y: 50,
                largura: 2880,
                altura: 1770,
            },
            0.85,
            2.0,
        );

        assert_eq!(
            alvo,
            Retangulo {
                x: 216,
                y: 182,
                largura: 2448,
                altura: 1505,
            }
        );
    }

    #[test]
    fn link_before_the_frontend_is_ready_waits_for_it() {
        let mut estado = EstadoLink::default();

        assert_eq!(estado.receber(String::from("/detail/1?tipo=track")), None);
        assert_eq!(
            estado.marcar_pronto(),
            Some(String::from("/detail/1?tipo=track"))
        );
        assert_eq!(estado.marcar_pronto(), None);
    }

    #[test]
    fn link_after_the_frontend_is_ready_is_delivered_at_once() {
        let mut estado = EstadoLink::default();
        estado.marcar_pronto();

        assert_eq!(
            estado.receber(String::from("/detail/2?tipo=album")),
            Some(String::from("/detail/2?tipo=album"))
        );
    }

    #[test]
    fn only_the_latest_link_waits() {
        let mut estado = EstadoLink::default();
        estado.receber(String::from("/detail/1?tipo=track"));
        estado.receber(String::from("/detail/2?tipo=album"));

        assert_eq!(
            estado.marcar_pronto(),
            Some(String::from("/detail/2?tipo=album"))
        );
    }

    #[test]
    fn extrai_major_da_saida_do_sw_vers() {
        assert_eq!(major_da_versao("26.1\n"), Some(26));
        assert_eq!(major_da_versao("15.6.1"), Some(15));
        assert_eq!(major_da_versao(""), None);
        assert_eq!(major_da_versao("tahoe"), None);
    }
}
