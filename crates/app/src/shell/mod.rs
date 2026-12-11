use std::sync::Arc;

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Task, Window, div, px,
};
use talune_tidal::api::TidalApi;

use crate::fake;
use crate::i18n;
use crate::theme::tokens::{color, size};

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Home,
    Settings,
}

pub struct Shell {
    view: View,
    fell_back: bool,
    gpu_label: String,
    discrete_label: String,
    locale_name: String,
    strings: i18n::RailStrings,
    settings: crate::settings::Settings,
    dirs: Option<talune_platform::paths::AppDirs>,
    ui_scale: f32,
    rails: Vec<fake::Rail>,
    tracks: Vec<fake::Track>,
    _home_task: Option<Task<()>>,
}

impl Shell {
    pub fn new(
        _window: &mut Window,
        cx: &mut Context<Self>,
        api: Option<Arc<TidalApi>>,
        settings: crate::settings::Settings,
        dirs: Option<talune_platform::paths::AppDirs>,
        fell_back: bool,
        gpu_label: String,
    ) -> Self {
        let locale = settings.locale;
        let mut this = Self {
            view: View::Home,
            fell_back,
            gpu_label,
            discrete_label: if settings.prefer_discrete_gpu {
                "ligada".into()
            } else {
                "desligada".into()
            },
            locale_name: i18n::locale_name(locale).into(),
            strings: i18n::rail(locale),
            ui_scale: settings.ui_scale,
            settings,
            dirs,
            rails: fake::home(),
            tracks: fake::tracks(20),
            _home_task: None,
        };
        if let Some(api) = api {
            let load = crate::runtime::spawn(async move { api.home().await });
            this._home_task = Some(cx.spawn(async move |this, cx| {
                if let Ok(Ok(shelves)) = load.await {
                    let rails = fake::rails_from_shelves(shelves);
                    if !rails.is_empty() {
                        let _ = this.update(cx, |shell, cx| {
                            shell.rails = rails;
                            cx.notify();
                        });
                    }
                }
            }));
        }
        this
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let item = |id: &str, label: &str, active: bool, view: View, cx: &mut Context<Self>| {
            div()
                .id(id.to_string())
                .h(px(size::SIDEBAR_ROW))
                .flex()
                .items_center()
                .px(px(12.0))
                .rounded(px(size::RADIUS_ART))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.view = view;
                    cx.notify();
                }))
                .when(active, |d| d.bg(gpui_kit::rgba(color::SURFACE_RAISED)))
                .text_color(gpui_kit::rgba(if active {
                    color::TEXT_PRIMARY
                } else {
                    color::TEXT_SECONDARY
                }))
                .child(label.to_string())
        };
        v_flex()
            .w(px(size::RAIL))
            .h_full()
            .flex_shrink_0()
            .bg(gpui_kit::rgba(color::SURFACE))
            .p(px(12.0))
            .gap(px(4.0))
            .child(
                div()
                    .text_size(px(20.0))
                    .text_color(gpui_kit::rgba(color::ACCENT))
                    .child("Talune"),
            )
            .child(item(
                "nav-music",
                self.strings.music,
                self.view == View::Home,
                View::Home,
                cx,
            ))
            .child(item(
                "nav-explore",
                self.strings.explore,
                false,
                View::Home,
                cx,
            ))
            .child(item("nav-feed", self.strings.feed, false, View::Home, cx))
            .child(item(
                "nav-collection",
                self.strings.collection,
                false,
                View::Home,
                cx,
            ))
            .child(item(
                "nav-playlists",
                self.strings.playlists,
                false,
                View::Home,
                cx,
            ))
            .child(item(
                "nav-recently",
                self.strings.recently,
                false,
                View::Home,
                cx,
            ))
            .child(div().flex_1())
            .child(item(
                "nav-settings",
                self.strings.settings,
                self.view == View::Settings,
                View::Settings,
                cx,
            ))
    }

    fn settings_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let row = |label: String, value: String| {
            h_flex()
                .w_full()
                .justify_between()
                .py(px(8.0))
                .child(
                    div()
                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                        .child(label),
                )
                .child(
                    div()
                        .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                        .child(value),
                )
        };
        v_flex()
            .flex_1()
            .w_full()
            .p(px(20.0))
            .gap(px(8.0))
            .child(
                div()
                    .text_size(px(18.0))
                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                    .child(self.strings.settings),
            )
            .child(row("GPU".into(), self.gpu_label.clone()))
            .child(
                h_flex()
                    .id("toggle-discrete-gpu")
                    .w_full()
                    .justify_between()
                    .py(px(8.0))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.settings.prefer_discrete_gpu = !this.settings.prefer_discrete_gpu;
                        this.discrete_label = if this.settings.prefer_discrete_gpu {
                            "ligada".into()
                        } else {
                            "desligada".into()
                        };
                        if let Some(dirs) = &this.dirs {
                            let _ = this.settings.save(dirs);
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                            .child("Aceleração por GPU dedicada"),
                    )
                    .child(
                        div()
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .child(self.discrete_label.clone()),
                    ),
            )
            .child(row("Idioma".into(), self.locale_name.clone()))
            .when(self.fell_back, |d| {
                d.child(
                    div()
                        .text_color(gpui_kit::rgba(color::ACCENT))
                        .child("GPU dedicada indisponível; usando a GPU padrão."),
                )
            })
    }

    fn top_bar(&self) -> impl IntoElement {
        h_flex()
            .h(px(size::TOP_BAR))
            .w_full()
            .items_center()
            .px(px(20.0))
            .gap(px(12.0))
            .child(
                div()
                    .w(px(320.0))
                    .h(px(32.0))
                    .flex()
                    .items_center()
                    .px(px(12.0))
                    .rounded(px(16.0))
                    .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                    .child(self.strings.search),
            )
            .child(div().flex_1())
            .child(
                div()
                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                    .child(self.strings.sign_in),
            )
    }

    fn home(&self) -> impl IntoElement {
        let mut content = v_flex().flex_1().w_full().p(px(20.0)).gap(px(24.0));
        for rail in &self.rails {
            let mut cards = h_flex().gap(px(16.0));
            for card in &rail.cards {
                cards = cards.child(
                    v_flex()
                        .w(px(160.0))
                        .gap(px(8.0))
                        .child(
                            div()
                                .w(px(160.0))
                                .h(px(160.0))
                                .rounded(px(size::RADIUS_ART))
                                .bg(gpui_kit::rgba(color::SURFACE_RAISED)),
                        )
                        .child(
                            div()
                                .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                .child(card.title.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                .child(card.subtitle.clone()),
                        ),
                );
            }
            content = content.child(
                v_flex()
                    .gap(px(12.0))
                    .child(
                        div()
                            .text_size(px(18.0))
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .child(rail.title.clone()),
                    )
                    .child(cards),
            );
        }
        let mut rows = v_flex().gap(px(2.0));
        for track in &self.tracks {
            rows = rows.child(
                h_flex()
                    .h(px(size::TRACK_ROW))
                    .items_center()
                    .px(px(8.0))
                    .gap(px(12.0))
                    .child(
                        div()
                            .w(px(size::COVER_ROW))
                            .h(px(size::COVER_ROW))
                            .flex_shrink_0()
                            .rounded(px(size::RADIUS_ART))
                            .bg(gpui_kit::rgba(color::SURFACE_RAISED)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .child(
                                div()
                                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                    .child(track.title.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                    .child(track.artist.clone()),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                            .child(track.duration),
                    ),
            );
        }
        content.child(
            v_flex()
                .gap(px(12.0))
                .child(
                    div()
                        .text_size(px(18.0))
                        .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                        .child(self.strings.tracks),
                )
                .child(rows),
        )
    }

    fn player_bar(&self) -> impl IntoElement {
        h_flex()
            .h(px(size::PLAYER_BAR))
            .w_full()
            .flex_shrink_0()
            .items_center()
            .px(px(16.0))
            .gap(px(16.0))
            .bg(gpui_kit::rgba(color::NOW_PLAYING_TINT))
            .border_t_1()
            .border_color(gpui_kit::rgba(color::BORDER))
            .child(
                div()
                    .w(px(size::COVER_PLAYER))
                    .h(px(size::COVER_PLAYER))
                    .flex_shrink_0()
                    .rounded(px(size::RADIUS_ART))
                    .bg(gpui_kit::rgba(color::SURFACE_RAISED)),
            )
            .child(
                v_flex()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .child("Hurricane"),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                            .child("Artista Falso"),
                    ),
            )
            .child(div().flex_1())
            .child(div().text_color(gpui_kit::rgba(color::ACCENT)).child("❚❚"))
            .child(
                div()
                    .px(px(8.0))
                    .rounded(px(999.0))
                    .border_1()
                    .border_color(gpui_kit::rgba(color::ACCENT))
                    .text_size(px(11.0))
                    .text_color(gpui_kit::rgba(color::ACCENT))
                    .child("LOSSLESS"),
            )
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if (self.ui_scale - 1.0).abs() > f32::EPSILON {
            let rem = px(16.0 * self.ui_scale);
            if window.rem_size() != rem {
                window.set_rem_size(rem);
            }
        }
        v_flex()
            .size_full()
            .bg(gpui_kit::rgba(color::BACKGROUND))
            .child(
                h_flex()
                    .flex_1()
                    .w_full()
                    .min_h_0()
                    .child(self.sidebar(cx))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .child(self.top_bar())
                            .child(if self.view == View::Settings {
                                self.settings_view(cx).into_any_element()
                            } else {
                                self.home().into_any_element()
                            }),
                    ),
            )
            .child(self.player_bar())
    }
}
