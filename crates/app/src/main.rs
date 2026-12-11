mod fake;
mod gpu;
mod i18n;
mod play;
mod runtime;
mod session;
mod settings;
mod shell;
mod theme;

use gpui_kit::{AppContext, WindowBounds, px, size};
use shell::Shell;

fn main() {
    env_logger::Builder::from_env(
        env_logger::Env::default()
            .default_filter_or("warn,talune_app::perf=info,gpui_wgpu::wgpu_context=info"),
    )
    .init();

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

    // GPU dedicada antes de qualquer janela (o Mesa lê o ambiente cedo).
    let app_settings = talune_platform::paths::AppDirs::for_app("com", "talune", "Talune")
        .map(|dirs| settings::Settings::load(&dirs))
        .unwrap_or_default();
    if gpu::apply_discrete_gpu_env(app_settings.prefer_discrete_gpu) {
        log::info!(target: "talune_app::perf", "GPU dedicada preferida: DRI_PRIME=1 aplicado");
    }

    let locale = app_settings.locale;
    gpui_kit::application().run(move |cx| {
        gpui_kit::init(cx);
        theme::init(cx);

        let bounds = gpui_kit::Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
        let options = gpui_kit::WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| Shell::new(window, cx, session::restore_api(), locale))
        })
        .expect("failed to open window");
    });
}
