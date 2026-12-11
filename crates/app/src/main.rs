mod fake;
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

    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        theme::init(cx);

        let bounds = gpui_kit::Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
        let options = gpui_kit::WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| Shell::new(window, cx))
        })
        .expect("failed to open window");
    });
}
