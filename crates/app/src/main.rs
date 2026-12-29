#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]
mod clip_audio;
mod clip_source;
mod clip_view;
mod cover_cache;
mod fake;
mod frame_retire;
mod globalmenu;
mod gpu;
mod http;
mod i18n;
mod lastfm_auth;
mod np_backdrop;
mod play;
mod runtime;
mod session;
mod settings;
mod shell;
mod still_cover_cache;
mod theme;
mod tray;
mod ui;
mod video_cover;
mod video_quality;

use gpui_kit::{AppContext, WindowBounds, px, size};
use shell::Shell;

/// Geometria inicial da janela a partir do estado salvo (`settings.json`).
///
/// Devolve `(x, y, w, h, maximizada)` quando o estado existe e tem o
/// tamanho mínimo (400x300); senão `None` e o chamador usa o padrão
/// (1280x800 centralizado).
fn bounds_iniciais(salvo: Option<&settings::JanelaEstado>) -> Option<(f32, f32, f32, f32, bool)> {
    let salvo = salvo?;
    if salvo.w < 400.0 || salvo.h < 300.0 {
        return None;
    }
    Some((salvo.x, salvo.y, salvo.w, salvo.h, salvo.maximizada))
}

/// Vigia o tema do SO e atualiza o global [`theme::NativeTheme`] quando
/// muda. Linux: sinal `Settings.Changed` do portal via D-Bus (crate já
/// presente). macOS/Windows: thread de polling do snapshot (a fonte
/// macOS não tem canal de notificação acessível sem classe observadora
/// ObjC; o `appearance_changed` da shell relê em paralelo).
#[cfg(target_os = "linux")]
fn spawn_native_watcher(cx: &mut gpui_kit::App) {
    let (tx, rx) = async_channel::unbounded::<theme::native::NativeSnapshot>();
    std::thread::spawn(move || {
        let Ok(conn) = dbus::ffidisp::Connection::new_session() else {
            log::warn!("accent do SO: sem sessao D-Bus para o vigia do portal");
            return;
        };
        let regra = "sender='org.freedesktop.portal.Desktop',\
            interface='org.freedesktop.portal.Settings',member='Changed'";
        if let Err(e) = conn.add_match(regra) {
            log::warn!("accent do SO: AddMatch do portal recusado: {e}");
            return;
        }
        for msg in conn.incoming(1000) {
            let membro = msg.member().map(|m| m.to_string());
            if msg.msg_type() == dbus::MessageType::Signal && membro.as_deref() == Some("Changed") {
                let snap = theme::native::snapshot();
                if tx.send_blocking(snap).is_err() {
                    return;
                }
            }
        }
    });
    cx.spawn(async move |cx| {
        while let Ok(snap) = rx.recv().await {
            cx.update(|cx| theme::atualizar_snapshot(cx, snap));
        }
    })
    .detach();
}

#[cfg(not(target_os = "linux"))]
fn spawn_native_watcher(cx: &mut gpui_kit::App) {
    let (tx, rx) = async_channel::unbounded::<theme::native::NativeSnapshot>();
    std::thread::spawn(move || {
        let mut ultimo = theme::native::snapshot();
        if tx.send_blocking(ultimo).is_err() {
            return;
        }
        loop {
            std::thread::sleep(std::time::Duration::from_secs(4));
            let snap = theme::native::snapshot();
            if snap != ultimo {
                ultimo = snap;
                if tx.send_blocking(snap).is_err() {
                    return;
                }
            }
        }
    });
    cx.spawn(async move |cx| {
        while let Ok(snap) = rx.recv().await {
            cx.update(|cx| theme::atualizar_snapshot(cx, snap));
        }
    })
    .detach();
}

/// Parâmetros para abrir a janela principal — reusados pela bandeja ao
/// reabrir (`mostrar_janela`).
#[derive(Clone)]
pub(crate) struct ParamsJanela {
    settings: crate::settings::Settings,
    dirs: Option<talune_platform::paths::AppDirs>,
    gpu_label: String,
    seed_artist: Option<u64>,
    seed_album: Option<u64>,
    para_bandeja: bool,
}

/// Fecha a janela ou a esconde na bandeja (remove; o app segue vivo com
/// `QuitMode::Explicit` e a bandeja reabre). Devolve se o chamador deve
/// remover: com bandeja já removeu aqui; sem bandeja, o chamador remove.
pub(crate) fn fechar_ou_esconder(window: &mut gpui_kit::Window, para_bandeja: bool) -> bool {
    if para_bandeja {
        window.remove_window();
        false
    } else {
        true
    }
}

/// Aplica o modo de saída ao `fechar_para_bandeja` (toggle em Ajustes).
/// Só prende a saída com bandeja instalada: sem ela não haveria escape.
pub(crate) fn aplicar_modo_quit(cx: &mut gpui_kit::App, para_bandeja: bool) {
    let explicito = para_bandeja && crate::tray::instalada(cx);
    cx.set_quit_mode(if explicito {
        gpui_kit::QuitMode::Explicit
    } else {
        gpui_kit::QuitMode::default()
    });
}

/// Traz a janela principal para a frente; se ela fechou de verdade,
/// reabre com os mesmos parâmetros.
pub(crate) fn mostrar_janela(cx: &mut gpui_kit::App, params: &ParamsJanela) {
    let janela = cx
        .try_global::<crate::tray::JanelaPrincipal>()
        .map(|janela| janela.0);
    if let Some(janela) = janela
        && cx
            .update_window(janela, |_, window, _| {
                window.activate_window();
            })
            .is_ok()
    {
        return;
    }
    let _ = abrir_janela(cx, params, true);
}

/// Abre a janela principal (geometria salva, GPU dedicada, sementes de
/// rota), registra o gancho de fechar-para-bandeja e publica a alça no
/// global [`crate::tray::JanelaPrincipal`].
fn abrir_janela(
    cx: &mut gpui_kit::App,
    params: &ParamsJanela,
    fell_back: bool,
) -> anyhow::Result<(
    gpui_kit::AnyWindowHandle,
    gpui_kit::Entity<crate::shell::Shell>,
)> {
    // `TALUNE_SCREEN="3520,0"` abre a janela no monitor cuja origem
    // é o par (x, y) dado — no Wayland o cliente não escolhe a
    // posição, mas escolhe em qual display a janela nasce.
    let display_id = std::env::var("TALUNE_SCREEN").ok().and_then(|valor| {
        let (x, y) = valor.split_once(',')?;
        let origem = gpui_kit::point(
            px(x.trim().parse::<f32>().ok()?),
            px(y.trim().parse::<f32>().ok()?),
        );
        cx.displays()
            .into_iter()
            .find(|d| d.bounds().origin == origem)
            .map(|d| d.id())
    });
    // Geometria salva volta onde o display contém o ponto; senão
    // centraliza com o tamanho salvo (o Wayland pode ignorar a
    // origem, mas o tamanho restaurado continua valendo).
    let restaurado = bounds_iniciais(params.settings.window_state.as_ref());
    let bounds = match restaurado {
        Some((x, y, w, h, _)) => {
            let origem = gpui_kit::point(px(x), px(y));
            let tamanho = size(px(w), px(h));
            let ponto_no_display = cx
                .displays()
                .into_iter()
                .any(|d| d.bounds().contains(&origem));
            if ponto_no_display {
                gpui_kit::Bounds {
                    origin: origem,
                    size: tamanho,
                }
            } else {
                gpui_kit::Bounds::centered(display_id, tamanho, cx)
            }
        }
        None => gpui_kit::Bounds::centered(display_id, size(px(1280.0), px(800.0)), cx),
    };
    let gpu_label = params.gpu_label.clone();
    let app_settings = params.settings.clone();
    let app_dirs = params.dirs.clone();
    let seed_artist = params.seed_artist;
    let seed_album = params.seed_album;
    let options = gpui_kit::WindowOptions {
        window_bounds: Some(match restaurado {
            Some((_, _, _, _, true)) => WindowBounds::Maximized(bounds),
            _ => WindowBounds::Windowed(bounds),
        }),
        // Moldura própria (Client) em todos os sistemas.
        titlebar: Some(gpui_kit::TitlebarOptions {
            title: Some("Talune".into()),
            appears_transparent: true,
            traffic_light_position: Some(gpui_kit::point(px(22.0), px(30.0))),
        }),
        // Como no Tauri no Windows: Linux desenha a barra;
        // macOS usa traffic lights nativas em (22, 30).
        window_decorations: Some(gpui_kit::WindowDecorations::Client),
        app_owns_titlebar_drag: true,
        // Mesmo app_id do Tauri: Plasma/GNOME casam ícone,
        // regras de janela e agrupamento por este id.
        app_id: Some("com.talune.client".into()),
        window_background: if app_settings.transparency {
            if cfg!(target_os = "macos") {
                gpui_kit::WindowBackgroundAppearance::Blurred
            } else if cfg!(target_os = "windows") {
                gpui_kit::WindowBackgroundAppearance::MicaBackdrop
            } else {
                gpui_kit::WindowBackgroundAppearance::Opaque
            }
        } else {
            gpui_kit::WindowBackgroundAppearance::Opaque
        },
        display_id,
        ..Default::default()
    };
    let (handle, shell) = gpui_kit::open_window(options, cx, move |window, cx| {
        let api = session::restore_api();
        let shell = cx.new(|cx| {
            Shell::new(
                window,
                cx,
                api.clone(),
                app_settings.clone(),
                app_dirs.clone(),
                fell_back,
                gpu_label,
            )
        });
        let shell_seed = shell.clone();
        let shell_seed_album = shell.clone();
        let api_album = api.clone();
        if let (Some(id), Some(api)) = (seed_artist, api) {
            let load =
                crate::runtime::spawn(async move { api.artist(talune_model::ArtistId(id)).await });
            cx.spawn(async move |cx| {
                if let Ok(Ok(artist)) = load.await {
                    let card = shell::card_of_artist(&artist);
                    shell_seed.update(cx, |shell, cx| {
                        shell.open_detail(&card, cx);
                    });
                } else {
                    log::warn!("seed --artist falhou (rede/token?)");
                }
            })
            .detach();
        }
        if let (Some(id), Some(api)) = (seed_album, api_album) {
            let load =
                crate::runtime::spawn(async move { api.album(talune_model::AlbumId(id)).await });
            cx.spawn(async move |cx| {
                if let Ok(Ok(album)) = load.await {
                    let card = shell::card_of_album(&album);
                    shell_seed_album.update(cx, |shell, cx| {
                        shell.open_detail(&card, cx);
                    });
                } else {
                    log::warn!("seed --album falhou (rede/token?)");
                }
            })
            .detach();
        }
        shell
    })?;
    // Fechar do SO sempre remove a janela: com bandeja o app segue vivo
    // (`QuitMode::Explicit`) e a bandeja reabre; sem bandeja, sai junto.
    let _ = cx.update_window(handle, |_, window, cx| {
        window.on_window_should_close(cx, move |_, _| true);
    });
    cx.set_global(crate::tray::JanelaPrincipal(handle));
    cx.set_global(crate::tray::AlcaShell(shell.downgrade()));
    Ok((handle, shell))
}

fn main() {
    env_logger::Builder::from_env(
        env_logger::Env::default()
            .default_filter_or("warn,talune_app::perf=info,gpui_wgpu::wgpu_context=info"),
    )
    .init();

    log::info!(
        "talune-protocol {}.{} plugado (core Velora Audio)",
        talune_protocol::PROTOCOL_MAJOR,
        talune_protocol::PROTOCOL_MINOR
    );
    let args: Vec<String> = std::env::args().skip(1).collect();

    // `--login`: fluxo de código de dispositivo, sem janela.
    if args.iter().any(|a| a == "--login") {
        let joined = runtime::runtime().block_on(runtime::spawn(session::login_device()));
        match joined {
            Ok(Ok(_)) => println!("Sessão guardada no cofre do sistema."),
            Ok(Err(error)) => {
                eprintln!("login falhou: {error}");
                std::process::exit(1);
            }
            Err(error) => {
                eprintln!("login falhou: {error}");
                std::process::exit(1);
            }
        }
        return;
    }

    // `--play <track_id> [segundos]`: toca de verdade pelo ALSA/PipeWire.
    if let Some(pos) = args.iter().position(|a| a == "--play") {
        let Some(id) = args.get(pos + 1).and_then(|v| v.parse::<u64>().ok()) else {
            eprintln!("uso: talune --play <track_id> [segundos]");
            std::process::exit(2);
        };
        let seconds = args
            .get(pos + 2)
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(20);
        let Some(api) = session::restore_api() else {
            eprintln!("sem sessão: rode `talune --login` primeiro");
            std::process::exit(1);
        };
        std::process::exit(if play::play_track(api, id, seconds) {
            0
        } else {
            1
        });
    }

    // `--artist <id>`: abre a janela já na página do artista (atalho).
    let seed_artist = args
        .iter()
        .position(|a| a == "--artist")
        .and_then(|pos| args.get(pos + 1).and_then(|v| v.parse::<u64>().ok()));

    // `--album <id>`: abre a janela já no álbum (atalho, como o --artist).
    let seed_album = args
        .iter()
        .position(|a| a == "--album")
        .and_then(|pos| args.get(pos + 1).and_then(|v| v.parse::<u64>().ok()));

    // GPU dedicada antes de qualquer janela (o Mesa lê o ambiente cedo).
    let app_dirs = talune_platform::paths::AppDirs::for_app("com", "talune", "Talune");
    let app_settings = app_dirs
        .as_ref()
        .map(settings::Settings::load)
        .unwrap_or_default();
    // Cada variável aplicada já é registrada no log dentro do `apply`.
    let aplicado = gpu::apply_discrete_gpu_env(app_settings.prefer_discrete_gpu);

    // A linha "GPU" mostra o fabricante honesto do sysfs (a discreta
    // quando o app a prendeu, senão a de boot); sem fabricante
    // conhecido, o padrão do catálogo. Nunca variável de ambiente: o
    // nome do adaptador só existe depois da primeira janela (o contexto
    // wgpu é `None` antes dela, ver `note_gpu_context` em `vendor/`).
    #[cfg(target_os = "linux")]
    let gpus = gpu::read_sysfs_gpus(std::path::Path::new(gpu::SYSFS_DRM));
    #[cfg(not(target_os = "linux"))]
    let gpus: Vec<gpu::PciGpu> = Vec::new();
    let padrao = i18n::rail(app_settings.locale).gpu_system_default;
    let gpu_label = gpu::gpu_vendor_label(&gpus, aplicado.zed_device_id)
        .map(str::to_string)
        .unwrap_or_else(|| gpu::gpu_display_label(None, padrao));
    // `--minimized`: abre já minimizado (entrada de autostart da bandeja).
    let minimizado = args.iter().any(|a| a == "--minimized");

    // Instância única: segunda cópia pede foco à primeira e sai sem janela.
    // A guarda sobrevive no `Arc` até o fim do `main` (o lock do slot cai
    // com ela); a tarefa do laço drena `commands` via `guarda_cmd`.
    let Some(guarda_instancia) = talune_platform::instance::claim("talune", "") else {
        let _ = talune_platform::instance::send("talune", "", "show");
        return;
    };
    // `Mutex`: o `Receiver` da guarda é `Send` mas não `Sync`; o dreno
    // roda só no laço principal, então o lock nunca contende de verdade.
    let guarda = std::sync::Arc::new(std::sync::Mutex::new(guarda_instancia));
    // Acorda o laço quando outra execução manda comando (a thread do
    // listener nunca toca o estado do app; o dreno roda no laço).
    let (tx_acorda, rx_acorda) = async_channel::unbounded::<()>();
    guarda
        .lock()
        .unwrap_or_else(|envenenado| envenenado.into_inner())
        .set_waker(move || {
            let _ = tx_acorda.send_blocking(());
        });
    let guarda_cmd = guarda.clone();

    // Autostart: preserva a escolha do usuário, refrescando a entrada para
    // o executável atual (só o perfil padrão sincroniza). No Linux é a
    // entrada XDG; no Windows, o valor `Run` do registro.
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    {
        if talune_platform::autostart::supported() && talune_platform::autostart::is_enabled() {
            let _ = talune_platform::autostart::sync(true, app_settings.fechar_para_bandeja, "");
        }
    }

    // Com fechar-para-bandeja ligado, fechar a última janela não sai:
    // só o Sair da bandeja encerra.
    let quit_mode = if app_settings.fechar_para_bandeja {
        gpui_kit::QuitMode::Explicit
    } else {
        gpui_kit::QuitMode::default()
    };
    gpui_kit::application()
        .with_assets(theme::AppAssets)
        .with_quit_mode(quit_mode)
        .run(move |cx| {
            gpui_kit::init(cx);
            theme::init(
                cx,
                theme::native::snapshot(),
                app_settings.accent_system && settings::accent_system_supported(),
            );
            spawn_native_watcher(cx);
            http::install(cx);

            let params = ParamsJanela {
                settings: app_settings.clone(),
                dirs: app_dirs.clone(),
                gpu_label,
                seed_artist,
                seed_album,
                para_bandeja: app_settings.fechar_para_bandeja,
            };
            if let Err(error) = abrir_janela(cx, &params, false) {
                if gpu::should_retry_without_dri_prime(aplicado.dri_prime, true) {
                    log::warn!("GPU dedicada indisponível; usando a GPU padrão ({error})");
                    // Só o que o app definiu sai (o `DRI_PRIME` do
                    // usuário fica): SAFETY ainda não há janela, o
                    // carregador e o wgpu relêem o ambiente.
                    for var in gpu::vars_to_unset(&aplicado) {
                        unsafe { std::env::remove_var(var) };
                    }
                    abrir_janela(cx, &params, true).expect("failed to open window");
                } else {
                    panic!("failed to open window: {error}");
                }
            }
            if minimizado {
                let janela = cx
                    .try_global::<crate::tray::JanelaPrincipal>()
                    .map(|janela| janela.0);
                if let Some(janela) = janela {
                    let _ = cx.update_window(janela, |_, window, _| {
                        window.minimize_window();
                    });
                }
            }
            let com_bandeja = params.para_bandeja;
            let params_cmd = params.clone();
            if let Err(error) = crate::tray::instalar(cx, params) {
                log::warn!("bandeja indisponível: {error}");
                // Sem bandeja real, fechar-para-bandeja vetaria a saída
                // sem deixar escape: volta ao padrão (sair ao fechar).
                if com_bandeja {
                    cx.set_quit_mode(gpui_kit::QuitMode::default());
                }
            }
            // Drena os comandos da instância única no laço do app: `show`
            // (2ª cópia) vira mostrar_janela; sem guarda o canal já nasce
            // morto e a tarefa encerra de uma vez.
            cx.spawn(async move |cx| {
                use std::sync::mpsc::TryRecvError as Tentativa;
                use talune_platform::instance::ControlCommand as Comando;
                loop {
                    let mut mostrar = false;
                    loop {
                        let pedido = guarda_cmd
                            .lock()
                            .unwrap_or_else(|envenenado| envenenado.into_inner())
                            .commands
                            .try_recv();
                        match pedido {
                            Ok(Comando::Show) => mostrar = true,
                            Ok(_) => {}
                            Err(Tentativa::Empty) => break,
                            Err(Tentativa::Disconnected) => return,
                        }
                    }
                    if mostrar {
                        cx.update(|cx| crate::mostrar_janela(cx, &params_cmd));
                    }
                    if rx_acorda.recv().await.is_err() {
                        return;
                    }
                }
            })
            .detach();
        });
}

#[cfg(test)]
mod tests {
    use super::bounds_iniciais;
    use crate::settings::JanelaEstado;

    #[test]
    fn sem_estado_salvo_usa_padrao() {
        assert_eq!(bounds_iniciais(None), None);
    }

    #[test]
    fn estado_pequeno_demais_eh_ignorado() {
        let salvo = JanelaEstado {
            x: 0.0,
            y: 0.0,
            w: 200.0,
            h: 200.0,
            maximizada: false,
        };
        assert_eq!(bounds_iniciais(Some(&salvo)), None);
    }

    #[test]
    fn estado_janela_normal_preserva_geometria() {
        let salvo = JanelaEstado {
            x: 100.0,
            y: 50.0,
            w: 1024.0,
            h: 640.0,
            maximizada: false,
        };
        assert_eq!(
            bounds_iniciais(Some(&salvo)),
            Some((100.0, 50.0, 1024.0, 640.0, false))
        );
    }

    #[test]
    fn estado_maximizado_preserva_tudo() {
        let salvo = JanelaEstado {
            x: 10.0,
            y: 20.0,
            w: 1280.0,
            h: 800.0,
            maximizada: true,
        };
        assert_eq!(
            bounds_iniciais(Some(&salvo)),
            Some((10.0, 20.0, 1280.0, 800.0, true))
        );
    }
}
