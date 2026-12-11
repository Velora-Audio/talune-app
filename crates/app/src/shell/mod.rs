use std::sync::Arc;

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Task, Window, div, px};
use talune_tidal::api::TidalApi;

use crate::fake;
use crate::i18n;
use crate::theme::tokens::{color, size};

pub struct Shell {
    strings: i18n::RailStrings,
    rails: Vec<fake::Rail>,
    tracks: Vec<fake::Track>,
    _home_task: Option<Task<()>>,
}

impl Shell {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>, api: Option<Arc<TidalApi>>, locale: crate::settings::Locale) -> Self {
        let mut this = Self {
            strings: i18n::rail(locale),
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

    fn sidebar(&self) -> impl IntoElement {
        let item = |label: &str, active: bool| {
            div()
                .h(px(size::SIDEBAR_ROW))
                .flex()
                .items_center()
                .px(px(12.0))
                .rounded(px(size::RADIUS_ART))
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
            .child(item(self.strings.music, true))
            .child(item(self.strings.explore, false))
            .child(item(self.strings.feed, false))
            .child(item(self.strings.collection, false))
            .child(item(self.strings.playlists, false))
            .child(item(self.strings.recently, false))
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
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .bg(gpui_kit::rgba(color::BACKGROUND))
            .child(
                h_flex()
                    .flex_1()
                    .w_full()
                    .min_h_0()
                    .child(self.sidebar())
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .child(self.top_bar())
                            .child(self.home()),
                    ),
            )
            .child(self.player_bar())
    }
}
