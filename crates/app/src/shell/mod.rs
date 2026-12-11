use std::sync::Arc;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Icon, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement, ObjectFit,
    ParentElement, Render, StatefulInteractiveElement, Styled, StyledImage, Task, Window, div, img,
    px,
};
use talune_tidal::api::TidalApi;

use crate::fake;
use crate::i18n;
use crate::theme::tokens::{color, size};

#[derive(Clone, PartialEq, Eq)]
enum View {
    Home,
    Explore,
    Feed,
    Collection,
    Search,
    Settings,
    NowPlaying,
    Auth,
    Mixes,
    Uploads,
    Videos,
    Activity,
    Profile,
    Credits,
    All(String),
    Detail {
        title: String,
        subtitle: String,
        image: Option<String>,
        tipo: fake::CardTipo,
    },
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
    rails_real: bool,
    search_input: Entity<InputState>,
    search_query: String,
    api: Option<Arc<TidalApi>>,
    playing: bool,
    queue_open: bool,
    lyrics: Vec<String>,
    detail_tracks: Vec<(String, String, String)>,
    feed_rails: Vec<fake::Rail>,
    search_rails: Vec<fake::Rail>,
    library_stats: Option<String>,
    auth_code: Option<talune_tidal::auth::DeviceCode>,
    auth_cancel: Option<tokio::sync::watch::Sender<bool>>,
    auth_deadline: Option<std::time::Instant>,
    auth_error: Option<String>,
    auth_busy: bool,
    _auth_task: Option<Task<()>>,
    scroll: gpui_kit::ScrollHandle,
    last_view_key: String,
    muted: bool,
    shuffle: bool,
    repeat_on: bool,
    search_focused: bool,
    focus: FocusHandle,
    _home_task: Option<Task<()>>,
    _play_task: Option<Task<()>>,
}

/// Maiúsculas com respiro (o GPUI não expõe tracking): hair space entre letras.
fn tracked_caps(text: &str) -> String {
    let upper = text.to_uppercase();
    let mut out = String::with_capacity(upper.len() * 2);
    let mut prev: Option<char> = None;
    for c in upper.chars() {
        if let Some(p) = prev
            && p != ' '
            && c != ' '
        {
            out.push('\u{200a}');
        }
        out.push(c);
        prev = Some(c);
    }
    out
}

fn icon(name: &str, tint: u32) -> Icon {
    icon_sized(name, tint, 16.0)
}

fn icon_sized(name: &str, tint: u32, size_px: f32) -> Icon {
    Icon::empty()
        .path(format!("talune/icons/{name}.svg"))
        .with_size(px(size_px))
        .text_color(gpui_kit::rgba(tint))
}

impl Shell {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        api: Option<Arc<TidalApi>>,
        settings: crate::settings::Settings,
        dirs: Option<talune_platform::paths::AppDirs>,
        fell_back: bool,
        gpu_label: String,
    ) -> Self {
        let locale = settings.locale;
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(i18n::rail(locale).search));
        cx.subscribe(&search_input, |this, _, event, cx| {
            match event {
                InputEvent::Focus => this.search_focused = true,
                InputEvent::Blur => this.search_focused = false,
                _ => {}
            }
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.search_query = this.search_input.read(cx).value().to_string();
                this.view = View::Search;
                if let Some(api) = this.api.clone() {
                    let query = this.search_query.clone();
                    let load = crate::runtime::spawn(async move { api.search(&query, 20).await });
                    cx.spawn(async move |this, cx| {
                        if let Ok(Ok(results)) = load.await {
                            let rails = fake::rails_from_search(results);
                            let _ = this.update(cx, |shell, cx| {
                                shell.search_rails = rails;
                                cx.notify();
                            });
                        }
                    })
                    .detach();
                }
                cx.notify();
            }
        })
        .detach();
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
            rails_real: false,
            search_input,
            search_query: String::new(),
            api: api.clone(),
            playing: false,
            queue_open: false,
            lyrics: Vec::new(),
            detail_tracks: Vec::new(),
            feed_rails: Vec::new(),
            search_rails: Vec::new(),
            auth_code: None,
            auth_cancel: None,
            auth_deadline: None,
            auth_error: None,
            auth_busy: false,
            _auth_task: None,
            library_stats: crate::session::load_grant().and_then(|grant| {
                let library =
                    talune_library_core::Library::open_for_user(&grant.user_id.to_string()).ok()?;
                let stats = library.stats().ok()?;
                Some(format!(
                    "{} músicas · {} álbuns · {} artistas · {} playlists · {} no histórico",
                    stats.tracks, stats.albums, stats.artists, stats.playlists, stats.history
                ))
            }),
            scroll: gpui_kit::ScrollHandle::new(),
            last_view_key: String::new(),
            muted: false,
            shuffle: false,
            repeat_on: false,
            search_focused: false,
            focus: focus_handle,
            _home_task: None,
            _play_task: None,
        };
        if let Some(api) = api {
            {
                let api = api.clone();
                let load = crate::runtime::spawn(async move { api.feed().await });
                cx.spawn(async move |this, cx| match load.await {
                    Ok(Ok(feed)) => {
                        let rails = fake::rails_from_feed(feed);
                        let _ = this.update(cx, |shell, cx| {
                            shell.feed_rails = rails;
                            cx.notify();
                        });
                    }
                    Ok(Err(error)) => {
                        log::warn!("feed TIDAL falhou; mantendo trilhos atuais: {error}")
                    }
                    Err(error) => {
                        log::warn!("feed TIDAL falhou; mantendo trilhos atuais: {error}")
                    }
                })
                .detach();
            }
            let load = crate::runtime::spawn(async move { api.home().await });
            this._home_task = Some(cx.spawn(async move |this, cx| match load.await {
                Ok(Ok(shelves)) => {
                    let rails = fake::rails_from_shelves(shelves);
                    if !rails.is_empty() {
                        let _ = this.update(cx, |shell, cx| {
                            shell.rails = rails;
                            shell.rails_real = true;
                            cx.notify();
                        });
                    }
                }
                Ok(Err(error)) => {
                    log::warn!("home TIDAL falhou; mantendo trilhos falsos: {error}")
                }
                Err(error) => {
                    log::warn!("home TIDAL falhou; mantendo trilhos falsos: {error}")
                }
            }));
        }
        this
    }

    fn nav_item(
        &self,
        id: &str,
        label: &str,
        name: &str,
        active: bool,
        view: View,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tint = if active {
            color::TEXT_PRIMARY
        } else {
            color::TEXT_SECONDARY
        };
        div()
            .id(id.to_string())
            .h(px(size::SIDEBAR_ROW))
            .flex()
            .items_center()
            .gap(px(12.0))
            .px(px(8.0))
            .rounded(px(size::RADIUS_ART * 2.0))
            .cursor_pointer()
            .when(active, |d| {
                d.bg(gpui_kit::rgba(0xFFFFFF26))
                    .border_l_2()
                    .border_color(gpui_kit::rgba(color::ACCENT))
            })
            .on_click(cx.listener({
                let view = view.clone();
                move |this, _, _, cx| {
                    this.view = view.clone();
                    cx.notify();
                }
            }))
            .child(icon(name, tint))
            .when(!self.settings.sidebar_recolhida, |d| {
                d.child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(gpui_kit::rgba(tint))
                        .child(label.to_string()),
                )
            })
    }

    fn section_title(&self, text: &str) -> impl IntoElement {
        if self.settings.sidebar_recolhida {
            return div().h(px(8.0));
        }
        div()
            .px(px(8.0))
            .pt(px(8.0))
            .pb(px(4.0))
            .text_size(px(11.0))
            .font_weight(gpui_kit::FontWeight::MEDIUM)
            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
            .child(tracked_caps(text))
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let s = self.strings;
        v_flex()
            .w(if self.settings.sidebar_recolhida {
                px(72.0)
            } else {
                px(size::RAIL)
            })
            .h_full()
            .flex_shrink_0()
            .bg(gpui_kit::rgba(color::BACKGROUND))
            .border_r_1()
            .border_color(gpui_kit::rgba(color::BORDER))
            .px(px(12.0))
            .pt(px(16.0))
            .pb(px(12.0))
            .gap(px(16.0))
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .pb(px(12.0))
                    .child(icon_sized("simbolo", color::TEXT_PRIMARY, 24.0))
                    .child(
                        div()
                            .id("toggle-sidebar")
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.settings.sidebar_recolhida = !this.settings.sidebar_recolhida;
                                if let Some(dirs) = &this.dirs {
                                    let _ = this.settings.save(dirs);
                                }
                                cx.notify();
                            }))
                            .child(icon("bx-arrow-from-left", color::TEXT_MUTED)),
                    ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .gap(px(16.0))
                    .child(
                        v_flex()
                            .gap(px(2.0))
                            .child(self.nav_item(
                                "nav-music",
                                s.music,
                                "bx-music",
                                self.view == View::Home,
                                View::Home,
                                cx,
                            ))
                            .child(self.nav_item(
                                "nav-explore",
                                s.explore,
                                "bx-globe",
                                self.view == View::Explore,
                                View::Explore,
                                cx,
                            ))
                            .child(self.nav_item(
                                "nav-feed",
                                s.feed,
                                "bx-bell",
                                self.view == View::Feed,
                                View::Feed,
                                cx,
                            )),
                    )
                    .child(
                        v_flex()
                            .gap(px(2.0))
                            .child(self.section_title(s.collection))
                            .child(self.nav_item(
                                "nav-recent-add",
                                s.recent_additions,
                                "bx-history",
                                self.view == View::Collection,
                                View::Collection,
                                cx,
                            ))
                            .child(self.nav_item(
                                "nav-artists",
                                s.artists,
                                "bx-microphone-alt-2",
                                self.view == View::Collection,
                                View::Collection,
                                cx,
                            ))
                            .child(self.nav_item(
                                "nav-albums",
                                s.albums,
                                "bx-album-covers",
                                self.view == View::Collection,
                                View::Collection,
                                cx,
                            ))
                            .child(self.nav_item(
                                "nav-tracks",
                                s.tracks,
                                "bx-music",
                                self.view == View::Collection,
                                View::Collection,
                                cx,
                            ))
                            .child(self.nav_item(
                                "nav-mixes",
                                s.mixes,
                                "bx-radio",
                                self.view == View::Mixes,
                                View::Mixes,
                                cx,
                            ))
                            .child(self.nav_item(
                                "nav-playlists",
                                s.playlists,
                                "bx-list-music",
                                self.view == View::Collection,
                                View::Collection,
                                cx,
                            ))
                            .child(self.nav_item(
                                "nav-downloads",
                                s.downloads,
                                "bx-arrow-to-bottom",
                                self.view == View::Collection,
                                View::Collection,
                                cx,
                            )),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(2.0))
                    .child(self.nav_item(
                        "nav-signin",
                        s.sign_in,
                        "bx-enter",
                        self.view == View::Auth,
                        View::Auth,
                        cx,
                    ))
                    .child(self.nav_item(
                        "nav-activity",
                        "Atividade",
                        "bx-captions",
                        self.view == View::Activity,
                        View::Activity,
                        cx,
                    ))
                    .child(self.nav_item(
                        "nav-settings",
                        s.settings,
                        "bx-cog",
                        self.view == View::Settings,
                        View::Settings,
                        cx,
                    )),
            )
    }

    fn top_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let pill = |content: gpui_kit::AnyElement| {
            h_flex()
                .items_center()
                .gap(px(4.0))
                .p(px(4.0))
                .rounded(px(999.0))
                .border_1()
                .border_color(gpui_kit::rgba(color::BORDER))
                .bg(gpui_kit::rgba(color::SURFACE))
                .child(content)
        };
        h_flex()
            .w_full()
            .flex_shrink_0()
            .justify_between()
            .items_center()
            .px(px(size::PAGE_PADDING))
            .py(px(16.0))
            .child(pill(
                h_flex()
                    .child(icon("bx-chevron-left", color::TEXT_MUTED))
                    .child(icon("bx-chevron-right", color::TEXT_MUTED))
                    .into_any_element(),
            ))
            .child(
                h_flex()
                    .items_center()
                    .gap(px(12.0))
                    .child(
                        h_flex()
                            .w(px(320.0))
                            .h(px(46.0))
                            .items_center()
                            .gap(px(8.0))
                            .px(px(12.0))
                            .rounded(px(999.0))
                            .border_1()
                            .border_color(gpui_kit::rgba(color::BORDER))
                            .bg(gpui_kit::rgba(color::SURFACE))
                            .child(icon("bx-search", color::TEXT_MUTED))
                            .child(
                                div()
                                    .flex_1()
                                    .child(Input::new(&self.search_input).appearance(false)),
                            ),
                    )
                    .child(
                        div()
                            .id("top-profile")
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.view = View::Profile;
                                cx.notify();
                            }))
                            .child(pill(
                                div()
                                    .h(px(32.0))
                                    .flex()
                                    .items_center()
                                    .px(px(12.0))
                                    .text_size(px(14.0))
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                    .child(self.strings.sign_in)
                                    .into_any_element(),
                            )),
                    ),
            )
    }

    fn convite(&self, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap(px(8.0))
            .p(px(24.0))
            .rounded(px(16.0))
            .border_1()
            .border_color(gpui_kit::rgba(color::BORDER))
            .bg(gpui_kit::rgba(color::SURFACE))
            .child(
                div()
                    .text_size(px(11.0))
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(gpui_kit::rgba(color::ACCENT))
                    .child(tracked_caps("Música")),
            )
            .child(
                div()
                    .text_size(px(20.0))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                    .child("Entre para ouvir"),
            )
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                    .child("Sua biblioteca, playlists e lançamentos dos artistas que você segue — com a sua conta TIDAL."),
            )
            .child(
                h_flex().child(
                div()
                    .id("home-entrar")
                    .px(px(16.0))
                    .py(px(8.0))
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .bg(gpui_kit::rgba(color::TEXT_PRIMARY))
                    .text_color(gpui_kit::rgba(color::BACKGROUND))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.view = View::Auth;
                        cx.notify();
                    }))
                    .child("Entrar com TIDAL"),
                ),
            )
    }

    fn hero(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let card = self.rails.first()?.cards.first()?.clone();
        Some(
            h_flex()
                .w_full()
                .gap(px(24.0))
                .p(px(24.0))
                .rounded(px(16.0))
                .border_1()
                .border_color(gpui_kit::rgba(color::BORDER))
                .bg(gpui_kit::rgba(color::SURFACE))
                .child(match &card.image {
                    Some(url) => div()
                        .w(px(192.0))
                        .h(px(192.0))
                        .flex_shrink_0()
                        .rounded(px(8.0))
                        .overflow_hidden()
                        .child(img(url.clone()).size_full().object_fit(ObjectFit::Cover))
                        .into_any_element(),
                    None => div()
                        .w(px(192.0))
                        .h(px(192.0))
                        .flex_shrink_0()
                        .rounded(px(8.0))
                        .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                        .into_any_element(),
                })
                .child(
                    v_flex()
                        .gap(px(8.0))
                        .justify_center()
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(gpui_kit::rgba(color::ACCENT))
                                .child(tracked_caps("Continuar ouvindo")),
                        )
                        .child(
                            div()
                                .text_size(px(24.0))
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                .child(card.title.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(14.0))
                                .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                .child(card.subtitle.clone()),
                        )
                        .child(
                            h_flex()
                                .gap(px(8.0))
                                .pt(px(8.0))
                                .child(crate::ui::botao(
                                    "hero-continuar",
                                    "Continuar",
                                    crate::ui::BotaoVariante::Primario,
                                ))
                                .child(
                                    div()
                                        .id("hero-detalhe")
                                        .cursor_pointer()
                                        .on_click(cx.listener({
                                            let card = card.clone();
                                            move |this, _, _, cx| {
                                                this.open_detail(&card, cx);
                                                cx.notify();
                                            }
                                        }))
                                        .child(crate::ui::botao(
                                            "hero-detalhe-inner",
                                            "Ver detalhe",
                                            crate::ui::BotaoVariante::Secundario,
                                        )),
                                ),
                        ),
                ),
        )
    }

    fn home(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let s = self.strings;
        let tab = |label: &str, selected: bool| {
            div()
                .h(px(32.0))
                .flex()
                .items_center()
                .px(px(12.0))
                .rounded(px(999.0))
                .when(selected, |d| {
                    d.bg(gpui_kit::rgba(0x33FFEE1A))
                        .text_color(gpui_kit::rgba(color::ACCENT))
                })
                .when(!selected, |d| {
                    d.text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                })
                .text_size(px(14.0))
                .font_weight(gpui_kit::FontWeight::MEDIUM)
                .child(label.to_string())
        };
        let mut content = v_flex().w_full().gap(px(24.0));
        if self.api.is_none() || !self.rails_real {
            content = content.child(self.convite(cx));
        } else if let Some(hero) = self.hero(cx) {
            content = content.child(hero);
        }
        let content = content.child(
            h_flex()
                .gap(px(2.0))
                .p(px(2.0))
                .rounded(px(999.0))
                .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                .child(tab(s.for_you, true))
                .child(tab(s.editorial, false))
                .child(
                    div()
                        .id("tab-uploads")
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.view = View::Uploads;
                            cx.notify();
                        }))
                        .child(tab("Uploads", false)),
                ),
        );
        content.child(self.home_rails(cx))
    }

    fn home_rails(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let rails = self.rails.clone();
        self.rails_owned(rails, cx)
    }

    fn rails_owned(&self, rails: Vec<fake::Rail>, cx: &mut Context<Self>) -> impl IntoElement {
        let mut content = v_flex().w_full().gap(px(24.0));
        for rail in &rails {
            let mut cards = h_flex()
                .id(format!("rail-{}", rail.title))
                .gap(px(12.0))
                .overflow_x_scroll();
            for card in &rail.cards {
                cards = cards.child(
                    div()
                        .id(card.id.clone())
                        .flex_shrink_0()
                        .cursor_pointer()
                        .on_click(cx.listener({
                            let card = card.clone();
                            move |this, _, _, cx| {
                                this.open_detail(&card, cx);
                                cx.notify();
                            }
                        }))
                        .child(crate::ui::cartao(card, &format!("card-{}", card.id))),
                );
            }
            content = content.child(
                v_flex()
                    .gap(px(12.0))
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_end()
                            .child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                    .child(rail.title.clone()),
                            )
                            .child(
                                h_flex()
                                    .gap(px(8.0))
                                    .child(icon("bx-chevron-left", color::TEXT_MUTED))
                                    .child(
                                        div()
                                            .id(format!("all-{}", rail.title))
                                            .cursor_pointer()
                                            .on_click(cx.listener({
                                                let title = rail.title.clone();
                                                move |this, _, _, cx| {
                                                    this.view = View::All(title.clone());
                                                    cx.notify();
                                                }
                                            }))
                                            .child(
                                                div()
                                                    .text_size(px(12.0))
                                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                                    .text_color(gpui_kit::rgba(
                                                        color::TEXT_SECONDARY,
                                                    ))
                                                    .child("Ver tudo"),
                                            ),
                                    ),
                            ),
                    )
                    .child(cards),
            );
        }
        content
    }

    fn open_detail(&mut self, card: &fake::Card, cx: &mut Context<Self>) {
        self.detail_tracks = Vec::new();
        self.view = View::Detail {
            title: card.title.clone(),
            subtitle: card.subtitle.clone(),
            image: card.image.clone(),
            tipo: card.tipo,
        };
        let Some(api) = self.api.clone() else {
            return;
        };
        let Some(id) = card
            .id
            .strip_prefix("album-")
            .and_then(|n| n.parse::<u64>().ok())
        else {
            return;
        };
        let load = crate::runtime::spawn(async move {
            api.album_tracks(talune_model::AlbumId(id), 0, 100).await
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(page)) = load.await {
                let rows: Vec<(String, String, String)> = page
                    .items
                    .iter()
                    .map(|t| {
                        (
                            t.title.clone(),
                            t.artists
                                .first()
                                .map(|a| a.name.clone())
                                .unwrap_or_default(),
                            format!("{}:{:02}", t.duration_secs / 60, t.duration_secs % 60),
                        )
                    })
                    .collect();
                let _ = this.update(cx, |shell, cx| {
                    shell.detail_tracks = rows;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn page_title(&self, text: &str) -> impl IntoElement {
        div()
            .text_size(px(24.0))
            .font_weight(gpui_kit::FontWeight::BOLD)
            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
            .child(text.to_string())
    }

    fn explore(&self, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap(px(24.0))
            .child(self.page_title(self.strings.explore))
            .child(self.home_rails(cx))
    }

    fn feed(&self, cx: &mut Context<Self>) -> impl IntoElement {
        if self.feed_rails.is_empty() {
            v_flex()
                .w_full()
                .gap(px(16.0))
                .child(self.page_title(self.strings.feed))
                .child(
                    div()
                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                        .child("Nenhuma novidade por aqui ainda."),
                )
                .into_any_element()
        } else {
            let rails = self.feed_rails.clone();
            v_flex()
                .w_full()
                .gap(px(24.0))
                .child(self.page_title(self.strings.feed))
                .child(self.rails_owned(rails, cx))
                .into_any_element()
        }
    }

    fn collection(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut content = v_flex()
            .w_full()
            .gap(px(24.0))
            .child(self.page_title(self.strings.collection));
        if let Some(stats) = &self.library_stats {
            content = content.child(
                div()
                    .text_size(px(14.0))
                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                    .child(stats.clone()),
            );
        }
        content.child(self.home_rails(cx))
    }

    fn detail(
        &self,
        title: &str,
        subtitle: &str,
        image: &Option<String>,
        tipo: fake::CardTipo,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tracks: Vec<(String, String, String)> = if self.detail_tracks.is_empty() {
            fake::album_tracks()
        } else {
            self.detail_tracks.clone()
        };
        let is_artist = tipo == fake::CardTipo::Artist;
        let cover = match image {
            Some(url) => div()
                .w(px(224.0))
                .h(px(224.0))
                .flex_shrink_0()
                .rounded(if is_artist { px(999.0) } else { px(8.0) })
                .overflow_hidden()
                .child(img(url.clone()).size_full().object_fit(ObjectFit::Cover))
                .into_any_element(),
            None => div()
                .w(px(224.0))
                .h(px(224.0))
                .flex_shrink_0()
                .rounded(if is_artist { px(999.0) } else { px(8.0) })
                .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                .into_any_element(),
        };
        let mut rows = v_flex().w_full().gap(px(2.0));
        // CabecalhoColunas: # | Título | Duração
        rows = rows.child(
            h_flex()
                .w_full()
                .h(px(32.0))
                .items_center()
                .gap(px(12.0))
                .px(px(8.0))
                .border_b_1()
                .border_color(gpui_kit::rgba(color::BORDER))
                .child(
                    div()
                        .w(px(32.0))
                        .text_size(px(12.0))
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child("#"),
                )
                .child(
                    div()
                        .flex_1()
                        .text_size(px(12.0))
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child(tracked_caps("Título")),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child(tracked_caps("Duração")),
                ),
        );
        for (i, (name, artist, duration)) in tracks.into_iter().enumerate() {
            rows = rows.child(crate::ui::linha_faixa(i, &name, &artist, &duration, false));
        }
        v_flex()
            .w_full()
            .gap(px(24.0))
            .child(
                h_flex().gap(px(24.0)).items_end().child(cover).child(
                    v_flex()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(gpui_kit::rgba(color::ACCENT))
                                .child(tracked_caps(if is_artist { "Artista" } else { "Álbum" })),
                        )
                        .child(
                            div()
                                .text_size(px(32.0))
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                .child(title.to_string()),
                        )
                        .child(
                            div()
                                .text_size(px(14.0))
                                .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                .child(subtitle.to_string()),
                        )
                        .child(
                            h_flex()
                                .gap(px(8.0))
                                .pt(px(8.0))
                                .child(
                                    div()
                                        .id("detail-play")
                                        .px(px(16.0))
                                        .py(px(8.0))
                                        .rounded(px(999.0))
                                        .cursor_pointer()
                                        .bg(gpui_kit::rgba(color::TEXT_PRIMARY))
                                        .text_color(gpui_kit::rgba(color::BACKGROUND))
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .on_click(
                                            cx.listener(|this, _, _, cx| this.toggle_play(cx)),
                                        )
                                        .child("Reproduzir"),
                                )
                                .child(
                                    div()
                                        .id("detail-shuffle")
                                        .px(px(16.0))
                                        .py(px(8.0))
                                        .rounded(px(999.0))
                                        .border_1()
                                        .border_color(gpui_kit::rgba(color::BORDER))
                                        .cursor_pointer()
                                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                        .child("Aleatório"),
                                )
                                .child(
                                    div()
                                        .id("detail-credits")
                                        .px(px(16.0))
                                        .py(px(8.0))
                                        .rounded(px(999.0))
                                        .border_1()
                                        .border_color(gpui_kit::rgba(color::BORDER))
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.view = View::Credits;
                                            cx.notify();
                                        }))
                                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                        .child("Créditos"),
                                )
                                .child(
                                    div()
                                        .id("detail-videos")
                                        .px(px(16.0))
                                        .py(px(8.0))
                                        .rounded(px(999.0))
                                        .border_1()
                                        .border_color(gpui_kit::rgba(color::BORDER))
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.view = View::Videos;
                                            cx.notify();
                                        }))
                                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                        .child("Vídeos"),
                                ),
                        ),
                ),
            )
            .child(rows)
    }

    fn search(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.search_query.to_lowercase();
        let mut rails = if self.search_rails.is_empty() {
            self.rails.clone()
        } else {
            self.search_rails.clone()
        };
        if !query.is_empty() {
            for rail in &mut rails {
                rail.cards.retain(|c| {
                    c.title.to_lowercase().contains(&query)
                        || c.subtitle.to_lowercase().contains(&query)
                });
            }
            rails.retain(|r| !r.cards.is_empty());
        }
        let mut content = v_flex()
            .w_full()
            .gap(px(24.0))
            .child(self.page_title(self.strings.search));
        if rails.is_empty() {
            content = content.child(self.not_found());
            return content;
        }
        content.child(self.rails_owned(rails, cx))
    }

    fn load_real(&mut self, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        {
            let api = api.clone();
            let load = crate::runtime::spawn(async move { api.feed().await });
            cx.spawn(async move |this, cx| match load.await {
                Ok(Ok(feed)) => {
                    let rails = fake::rails_from_feed(feed);
                    let _ = this.update(cx, |shell, cx| {
                        shell.feed_rails = rails;
                        cx.notify();
                    });
                }
                Ok(Err(error)) => {
                    log::warn!("feed TIDAL falhou; mantendo trilhos atuais: {error}")
                }
                Err(error) => {
                    log::warn!("feed TIDAL falhou; mantendo trilhos atuais: {error}")
                }
            })
            .detach();
        }
        let load = crate::runtime::spawn(async move { api.home().await });
        self._home_task = Some(cx.spawn(async move |this, cx| match load.await {
            Ok(Ok(shelves)) => {
                let rails = fake::rails_from_shelves(shelves);
                if !rails.is_empty() {
                    let _ = this.update(cx, |shell, cx| {
                        shell.rails = rails;
                        shell.rails_real = true;
                        cx.notify();
                    });
                }
            }
            Ok(Err(error)) => {
                log::warn!("home TIDAL falhou; mantendo trilhos falsos: {error}")
            }
            Err(error) => {
                log::warn!("home TIDAL falhou; mantendo trilhos falsos: {error}")
            }
        }));
    }

    fn start_login(&mut self, cx: &mut Context<Self>) {
        if self.auth_busy {
            return;
        }
        self.auth_busy = true;
        self.auth_error = None;
        cx.notify();
        let begin = crate::runtime::spawn(crate::session::device_begin());
        cx.spawn(async move |this, cx| {
            match begin.await {
                Ok(Ok((code, cancel))) => {
                    let _ = this.update(cx, |shell, cx| {
                        shell.auth_deadline = Some(
                            std::time::Instant::now()
                                + std::time::Duration::from_secs(code.expires_in),
                        );
                        if let Err(error) = open::that(&code.verification_uri_complete) {
                            shell.auth_error = Some(format!(
                                "Não abri o navegador ({error}). Abra: {}",
                                code.verification_uri_complete
                            ));
                        }
                        shell.auth_code = Some(code.clone());
                        shell.auth_cancel = Some(cancel.clone());
                        cx.notify();
                        // O poll roda numa thread (block_on fora da UI).
                        let (tx, rx) = async_channel::bounded::<Result<(), String>>(1);
                        let rx_cancel = cancel.subscribe();
                        std::thread::spawn(move || {
                            let result = crate::runtime::runtime()
                                .block_on(crate::session::device_finish(code, rx_cancel))
                                .map(|_| ())
                                .map_err(|e| e.to_string());
                            let _ = tx.try_send(result);
                        });
                        shell._auth_task =
                            Some(cx.spawn(async move |this, cx| match rx.recv().await {
                                Ok(Ok(())) => {
                                    let _ = this.update(cx, |shell, cx| {
                                        shell.auth_busy = false;
                                        shell.auth_code = None;
                                        shell.api = crate::session::restore_api();
                                        shell.load_real(cx);
                                        shell.view = View::Home;
                                        cx.notify();
                                    });
                                }
                                Ok(Err(error)) => {
                                    let _ = this.update(cx, |shell, cx| {
                                        shell.auth_busy = false;
                                        shell.auth_error = Some(error);
                                        cx.notify();
                                    });
                                }
                                Err(_) => {}
                            }));
                        // Tick de 1s para a contagem regressiva.
                        let (tick_tx, tick_rx) = async_channel::bounded::<()>(1);
                        std::thread::spawn(move || {
                            loop {
                                std::thread::sleep(std::time::Duration::from_secs(1));
                                if tick_tx.try_send(()).is_err() {
                                    break;
                                }
                            }
                        });
                        cx.spawn(async move |this, cx| {
                            while tick_rx.recv().await.is_ok() {
                                let alive = this
                                    .update(cx, |shell, cx| {
                                        let alive = shell.auth_code.is_some();
                                        if alive {
                                            cx.notify();
                                        }
                                        alive
                                    })
                                    .unwrap_or(false);
                                if !alive {
                                    break;
                                }
                            }
                        })
                        .detach();
                    });
                }
                Ok(Err(error)) => {
                    let _ = this.update(cx, |shell, cx| {
                        shell.auth_busy = false;
                        shell.auth_error = Some(error.to_string());
                        cx.notify();
                    });
                }
                Err(error) => {
                    let _ = this.update(cx, |shell, cx| {
                        shell.auth_busy = false;
                        shell.auth_error = Some(error.to_string());
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }

    fn auth(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut content = v_flex()
            .w_full()
            .items_center()
            .gap(px(16.0))
            .pt(px(48.0))
            .child(icon_sized("simbolo", color::ACCENT, 24.0))
            .child(self.page_title("Entrar no TIDAL"));
        if let Some(code) = &self.auth_code {
            let remaining = self
                .auth_deadline
                .map(|d| {
                    d.saturating_duration_since(std::time::Instant::now())
                        .as_secs()
                })
                .unwrap_or(0);
            content = content
                .child(
                    div()
                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                        .child("Confira no navegador e confirme este código:"),
                )
                .child(
                    div()
                        .text_size(px(32.0))
                        .font_weight(gpui_kit::FontWeight::BOLD)
                        .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                        .child(code.user_code.clone()),
                )
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::ACCENT))
                        .child(code.verification_uri_complete.clone()),
                )
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child(format!(
                            "Expira em {}:{:02} — aguardando você confirmar…",
                            remaining / 60,
                            remaining % 60
                        )),
                )
                .child(
                    h_flex()
                        .gap(px(8.0))
                        .child(
                            div()
                                .id("auth-open")
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(code) = &this.auth_code
                                        && let Err(error) =
                                            open::that(&code.verification_uri_complete)
                                    {
                                        this.auth_error = Some(format!(
                                            "Não abri o navegador ({error}). Abra: {}",
                                            code.verification_uri_complete
                                        ));
                                        cx.notify();
                                    }
                                }))
                                .child(crate::ui::botao(
                                    "auth-open-inner",
                                    "Abrir página",
                                    crate::ui::BotaoVariante::Primario,
                                )),
                        )
                        .child(
                            div()
                                .id("auth-cancel")
                                .px(px(16.0))
                                .py(px(8.0))
                                .rounded(px(8.0))
                                .border_1()
                                .border_color(gpui_kit::rgba(color::BORDER))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(cancel) = &this.auth_cancel {
                                        cancel.send_replace(true);
                                    }
                                    this.auth_code = None;
                                    this.auth_busy = false;
                                    cx.notify();
                                }))
                                .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                .child("Cancelar"),
                        ),
                );
        } else if self.auth_busy {
            content = content.child(
                div()
                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                    .child("Gerando código…"),
            );
        } else {
            content = content
                .child(
                    div()
                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                        .child("Abra o link, confirme o código e volte — a sessão fica guardada no cofre do sistema."),
                )
                .child(
                    div()
                        .id("start-login")
                        .px(px(20.0))
                        .py(px(10.0))
                        .rounded(px(999.0))
                        .cursor_pointer()
                        .bg(gpui_kit::rgba(color::ACCENT))
                        .text_color(gpui_kit::rgba(color::BACKGROUND))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .on_click(cx.listener(|this, _, _, cx| this.start_login(cx)))
                        .child("Entrar com código"),
                );
        }
        if let Some(error) = &self.auth_error {
            content = content.child(
                div()
                    .text_color(gpui_kit::rgba(0xFF5A5FFF))
                    .child(error.clone()),
            );
        }
        content
    }

    fn mixes(&self, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap(px(24.0))
            .child(self.page_title("Mixes"))
            .child(self.home_rails(cx))
    }

    fn uploads(&self) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap(px(16.0))
            .child(self.page_title("Uploads"))
            .child(
                div()
                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                    .child("Seus uploads aparecem aqui quando a conta envia faixas."),
            )
    }

    fn videos(&self, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap(px(24.0))
            .child(self.page_title("Vídeos"))
            .child(self.home_rails(cx))
    }

    fn activity(&self) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap(px(16.0))
            .child(self.page_title("Atividade"))
            .child(
                div()
                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                    .child("Seu histórico de escuta por mês aparece aqui."),
            )
    }

    fn profile(&self) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap(px(16.0))
            .child(self.page_title("Perfil"))
            .child(
                div()
                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                    .child("Conta, plano e dispositivos da sua assinatura TIDAL."),
            )
    }

    fn credits(&self) -> impl IntoElement {
        let mut rows = v_flex().w_full().gap(px(2.0));
        for (name, role) in [
            ("Artista Falso", "Artista principal"),
            ("Produtor Falso", "Produção"),
            ("Compositor Falso", "Composição"),
        ] {
            rows = rows.child(
                h_flex()
                    .w_full()
                    .h(px(size::TRACK_ROW))
                    .items_center()
                    .gap(px(12.0))
                    .px(px(8.0))
                    .child(
                        div()
                            .w(px(size::COVER_ROW))
                            .h(px(size::COVER_ROW))
                            .flex_shrink_0()
                            .rounded(px(999.0))
                            .bg(gpui_kit::rgba(color::SURFACE_RAISED)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .child(
                                div()
                                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                    .child(name),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                    .child(role),
                            ),
                    ),
            );
        }
        v_flex()
            .w_full()
            .gap(px(16.0))
            .child(self.page_title("Créditos"))
            .child(rows)
    }

    fn not_found(&self) -> impl IntoElement {
        v_flex()
            .w_full()
            .items_center()
            .gap(px(12.0))
            .pt(px(48.0))
            .child(self.page_title("Página não encontrada"))
            .child(
                div()
                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                    .child("Este endereço não existe no Talune."),
            )
    }

    fn all_grid(&self, title: &str, cx: &mut Context<Self>) -> impl IntoElement {
        let rails: Vec<fake::Rail> = vec![fake::Rail {
            title: title.to_string(),
            cards: self.rails.iter().flat_map(|r| r.cards.clone()).collect(),
        }];
        v_flex()
            .w_full()
            .gap(px(24.0))
            .child(self.page_title(title))
            .child(self.rails_owned(rails, cx))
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
            .w_full()
            .gap(px(8.0))
            .child(
                div()
                    .text_size(px(20.0))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                    .child(self.strings.settings),
            )
            .child(self.section_title("Áudio"))
            .child(row("GPU".into(), self.gpu_label.clone()))
            .child(
                h_flex()
                    .id("toggle-discrete-gpu")
                    .w_full()
                    .justify_between()
                    .py(px(8.0))
                    .cursor_pointer()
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
            .child(self.section_title("Idioma"))
            .child(row("Idioma / Language".into(), self.locale_name.clone()))
            .child(self.section_title("Sistema"))
            .child(row("Versão".into(), "0.1.0".into()))
            .child(
                h_flex()
                    .id("cycle-quality")
                    .w_full()
                    .justify_between()
                    .py(px(8.0))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.settings.quality = match this.settings.quality.as_str() {
                            "low" => "lossless".into(),
                            "lossless" => "hi_res".into(),
                            _ => "low".into(),
                        };
                        if let Some(dirs) = &this.dirs {
                            let _ = this.settings.save(dirs);
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                            .child("Qualidade de áudio (clique troca)"),
                    )
                    .child(
                        div()
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .child(self.settings.quality.clone()),
                    ),
            )
            .child(
                h_flex()
                    .id("toggle-explicit")
                    .w_full()
                    .justify_between()
                    .py(px(8.0))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.settings.filter_explicit = !this.settings.filter_explicit;
                        if let Some(dirs) = &this.dirs {
                            let _ = this.settings.save(dirs);
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                            .child("Filtrar conteúdo explícito"),
                    )
                    .child(div().text_color(gpui_kit::rgba(color::TEXT_PRIMARY)).child(
                        if self.settings.filter_explicit {
                            "ligado"
                        } else {
                            "desligado"
                        },
                    )),
            )
            .when(self.fell_back, |d| {
                d.child(
                    div()
                        .text_color(gpui_kit::rgba(color::ACCENT))
                        .child("GPU dedicada indisponível; usando a GPU padrão."),
                )
            })
    }

    fn toggle_play(&mut self, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        if self.playing {
            return;
        }
        self.playing = true;
        cx.notify();
        let track_id = self
            .rails
            .iter()
            .flat_map(|r| &r.cards)
            .find_map(|c| {
                c.id.strip_prefix("track-")
                    .and_then(|n| n.parse::<u64>().ok())
            })
            .unwrap_or(77646168);
        {
            let api = api.clone();
            let load =
                crate::runtime::spawn(
                    async move { api.lyrics(talune_model::TrackId(track_id)).await },
                );
            cx.spawn(async move |this, cx| {
                if let Ok(Ok(Some(lyrics))) = load.await {
                    let lines: Vec<String> = lyrics.lines.iter().map(|l| l.text.clone()).collect();
                    let _ = this.update(cx, |shell, cx| {
                        shell.lyrics = lines;
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        let (tx, rx) = async_channel::bounded::<bool>(1);
        std::thread::spawn(move || {
            let heard = crate::play::play_track(api, track_id, 30);
            let _ = tx.try_send(heard);
        });
        self._play_task = Some(cx.spawn(async move |this, cx| {
            let _ = rx.recv().await;
            let _ = this.update(cx, |shell, cx| {
                shell.playing = false;
                cx.notify();
            });
        }));
    }

    fn queue_panel(&self) -> impl IntoElement {
        let mut rows = v_flex().w_full().gap(px(2.0));
        for (name, artist, duration) in fake::album_tracks().into_iter().take(6) {
            rows = rows.child(
                h_flex()
                    .w_full()
                    .h(px(size::TRACK_ROW))
                    .items_center()
                    .gap(px(12.0))
                    .px(px(8.0))
                    .child(
                        div()
                            .w(px(size::COVER_ROW))
                            .h(px(size::COVER_ROW))
                            .flex_shrink_0()
                            .rounded(px(8.0))
                            .bg(gpui_kit::rgba(color::SURFACE_RAISED)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                    .child(name),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                    .child(artist),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                            .child(duration),
                    ),
            );
        }
        v_flex()
            .w(px(size::QUEUE_PANEL))
            .h_full()
            .flex_shrink_0()
            .border_l_1()
            .border_color(gpui_kit::rgba(color::BORDER))
            .p(px(16.0))
            .gap(px(12.0))
            .child(
                div()
                    .text_size(px(18.0))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                    .child("Fila"),
            )
            .child(rows)
    }

    fn now_playing(&self) -> impl IntoElement {
        v_flex()
            .w_full()
            .items_center()
            .gap(px(20.0))
            .pt(px(24.0))
            .child(
                h_flex()
                    .gap(px(2.0))
                    .p(px(2.0))
                    .rounded(px(999.0))
                    .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                    .child(
                        div()
                            .px(px(12.0))
                            .py(px(6.0))
                            .rounded(px(999.0))
                            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                            .child("Fila"),
                    )
                    .child(
                        div()
                            .px(px(12.0))
                            .py(px(6.0))
                            .rounded(px(999.0))
                            .bg(gpui_kit::rgba(0x33FFEE1A))
                            .text_color(gpui_kit::rgba(color::ACCENT))
                            .child("Letras"),
                    )
                    .child(
                        div()
                            .px(px(12.0))
                            .py(px(6.0))
                            .rounded(px(999.0))
                            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                            .child("Compartilhar"),
                    ),
            )
            .child(
                div()
                    .w(px(320.0))
                    .h(px(320.0))
                    .rounded(px(12.0))
                    .bg(gpui_kit::rgba(color::SURFACE_RAISED)),
            )
            .child(
                div()
                    .text_size(px(24.0))
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                    .child("Hurricane"),
            )
            .child(
                div()
                    .text_size(px(16.0))
                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                    .child("Artista Falso"),
            )
            .children(if self.lyrics.is_empty() {
                vec![
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child("Letra sincronizada aparece aqui quando a faixa toca.")
                        .into_any_element(),
                ]
            } else {
                self.lyrics
                    .iter()
                    .take(12)
                    .map(|line| {
                        div()
                            .text_size(px(16.0))
                            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                            .child(line.clone())
                            .into_any_element()
                    })
                    .collect()
            })
    }

    fn player_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let ctrl = |name: &str, tint: u32| icon(name, tint);
        h_flex()
            .h(px(size::PLAYER_BAR))
            .w_full()
            .flex_shrink_0()
            .items_center()
            .px(px(16.0))
            .py(px(8.0))
            .gap(px(16.0))
            .border_t_1()
            .border_color(gpui_kit::rgba(color::BORDER))
            .bg(gpui_kit::rgba(color::SURFACE))
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(px(12.0))
                    .child(
                        div()
                            .id("open-now-playing")
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.view = View::NowPlaying;
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .w(px(size::COVER_PLAYER))
                                    .h(px(size::COVER_PLAYER))
                                    .flex_shrink_0()
                                    .rounded(px(8.0))
                                    .bg(gpui_kit::rgba(color::SURFACE_RAISED)),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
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
                    .child(ctrl("bx-heart", color::TEXT_SECONDARY))
                    .child(ctrl("bx-dots-horizontal", color::TEXT_SECONDARY)),
            )
            .child(
                v_flex()
                    .flex_1()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(16.0))
                            .child(
                                div()
                                    .id("toggle-shuffle")
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.shuffle = !this.shuffle;
                                        cx.notify();
                                    }))
                                    .child(ctrl(
                                        "bx-shuffle",
                                        if self.shuffle {
                                            color::ACCENT
                                        } else {
                                            color::TEXT_SECONDARY
                                        },
                                    )),
                            )
                            .child(ctrl("bx-skip-previous", color::TEXT_PRIMARY))
                            .child(
                                div()
                                    .id("player-toggle")
                                    .w(px(48.0))
                                    .h(px(48.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(8.0))
                                    .cursor_pointer()
                                    .hover(|st| st.bg(gpui_kit::rgba(0xFFFFFF0F)))
                                    .on_click(cx.listener(|this, _, _, cx| this.toggle_play(cx)))
                                    .child(icon_sized(
                                        if self.playing { "bx-pause" } else { "bx-play" },
                                        color::TEXT_PRIMARY,
                                        24.0,
                                    )),
                            )
                            .child(ctrl("bx-skip-next", color::TEXT_PRIMARY))
                            .child(
                                div()
                                    .id("toggle-repeat")
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.repeat_on = !this.repeat_on;
                                        cx.notify();
                                    }))
                                    .child(ctrl(
                                        "bx-repeat",
                                        if self.repeat_on {
                                            color::ACCENT
                                        } else {
                                            color::TEXT_SECONDARY
                                        },
                                    )),
                            ),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                    .child("1:12"),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .h(px(4.0))
                                    .rounded(px(999.0))
                                    .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                    .child(
                                        div()
                                            .w(px(120.0))
                                            .h(px(4.0))
                                            .rounded(px(999.0))
                                            .bg(gpui_kit::rgba(color::ACCENT)),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                    .child("3:42"),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .flex_1()
                    .justify_end()
                    .items_center()
                    .gap(px(8.0))
                    .child(ctrl("bx-captions", color::TEXT_SECONDARY))
                    .child(ctrl("bx-speaker", color::TEXT_SECONDARY))
                    .child(ctrl("bx-volume-full", color::TEXT_SECONDARY))
                    .child(
                        div()
                            .w(px(80.0))
                            .h(px(4.0))
                            .rounded(px(999.0))
                            .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                            .child(
                                div()
                                    .w(px(52.0))
                                    .h(px(4.0))
                                    .rounded(px(999.0))
                                    .bg(gpui_kit::rgba(color::TEXT_SECONDARY)),
                            ),
                    )
                    .child(
                        div()
                            .id("quality-pill")
                            .px(px(8.0))
                            .py(px(2.0))
                            .rounded(px(999.0))
                            .border_1()
                            .border_color(gpui_kit::rgba(match self.settings.quality.as_str() {
                                "hi_res" => 0xFFD432FF,
                                _ => color::ACCENT,
                            }))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.settings.quality = match this.settings.quality.as_str() {
                                    "low" => "lossless".into(),
                                    "lossless" => "hi_res".into(),
                                    _ => "low".into(),
                                };
                                if let Some(dirs) = &this.dirs {
                                    let _ = this.settings.save(dirs);
                                }
                                cx.notify();
                            }))
                            .text_size(px(10.0))
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .text_color(gpui_kit::rgba(match self.settings.quality.as_str() {
                                "hi_res" => 0xFFD432FF,
                                _ => color::ACCENT,
                            }))
                            .child(match self.settings.quality.as_str() {
                                "low" => "LOW",
                                "hi_res" => "HI-RES",
                                _ => "LOSSLESS",
                            }),
                    )
                    .child(
                        div()
                            .id("toggle-queue")
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.queue_open = !this.queue_open;
                                cx.notify();
                            }))
                            .child(ctrl("bx-queue", color::TEXT_SECONDARY)),
                    ),
            )
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // F6: troca de vista volta ao topo.
        let view_key = match &self.view {
            View::Detail { title, .. } => format!("detail-{title}"),
            View::All(title) => format!("all-{title}"),
            View::Home => "home".to_string(),
            View::Explore => "explore".to_string(),
            View::Feed => "feed".to_string(),
            View::Collection => "collection".to_string(),
            View::Search => "search".to_string(),
            View::Settings => "settings".to_string(),
            View::NowPlaying => "now".to_string(),
            View::Auth => "auth".to_string(),
            View::Mixes => "mixes".to_string(),
            View::Uploads => "uploads".to_string(),
            View::Videos => "videos".to_string(),
            View::Activity => "activity".to_string(),
            View::Profile => "profile".to_string(),
            View::Credits => "credits".to_string(),
        };
        if view_key != self.last_view_key {
            self.last_view_key = view_key;
            self.scroll.set_offset(gpui_kit::point(px(0.0), px(0.0)));
        }
        if (self.ui_scale - 1.0).abs() > f32::EPSILON {
            let rem = px(16.0 * self.ui_scale);
            if window.rem_size() != rem {
                window.set_rem_size(rem);
            }
        }
        v_flex()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(
                cx.listener(|this, event: &gpui_kit::KeyDownEvent, _window, cx| {
                    if this.search_focused || event.keystroke.modifiers.modified() {
                        return;
                    }
                    match event.keystroke.key.as_str() {
                        "space" => this.toggle_play(cx),
                        "m" => {
                            this.muted = !this.muted;
                            cx.notify();
                        }
                        _ => {}
                    }
                }),
            )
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
                            .child(self.top_bar(cx))
                            .child(
                                div()
                                    .id("content-scroll")
                                    .flex_1()
                                    .min_h_0()
                                    .w_full()
                                    .overflow_y_scroll()
                                    .track_scroll(&self.scroll)
                                    .px(px(size::PAGE_PADDING))
                                    .py(px(24.0))
                                    .child(match &self.view {
                                        View::Settings => self.settings_view(cx).into_any_element(),
                                        View::Explore => self.explore(cx).into_any_element(),
                                        View::Feed => self.feed(cx).into_any_element(),
                                        View::Collection => self.collection(cx).into_any_element(),
                                        View::Search => self.search(cx).into_any_element(),
                                        View::NowPlaying => self.now_playing().into_any_element(),
                                        View::Auth => self.auth(cx).into_any_element(),
                                        View::Mixes => self.mixes(cx).into_any_element(),
                                        View::Uploads => self.uploads().into_any_element(),
                                        View::Videos => self.videos(cx).into_any_element(),
                                        View::Activity => self.activity().into_any_element(),
                                        View::Profile => self.profile().into_any_element(),
                                        View::Credits => self.credits().into_any_element(),
                                        View::All(title) => {
                                            let title = title.clone();
                                            self.all_grid(&title, cx).into_any_element()
                                        }
                                        View::Detail {
                                            title,
                                            subtitle,
                                            image,
                                            tipo,
                                        } => {
                                            let (title, subtitle, image) =
                                                (title.clone(), subtitle.clone(), image.clone());
                                            self.detail(&title, &subtitle, &image, *tipo, cx)
                                                .into_any_element()
                                        }
                                        View::Home => self.home(cx).into_any_element(),
                                    }),
                            ),
                    )
                    .when(self.queue_open, |d| d.child(self.queue_panel())),
            )
            .child(self.player_bar(cx))
    }
}
