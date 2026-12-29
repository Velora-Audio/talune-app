//! Componentes visuais compartilhados: botão, cartão e linha de faixa.

use gpui_kit::component::{Icon, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ObjectFit, ParentElement, StatefulInteractiveElement,
    Styled, StyledImage, div, img, px,
};

use crate::fake;
use crate::shell::Shell;
use crate::theme::tokens::{color, size};

fn icon(name: &str, tint: u32, size_px: f32) -> Icon {
    Icon::empty()
        .path(format!("talune/icons/{name}.svg"))
        .with_size(px(size_px))
        .text_color(gpui_kit::rgba(tint))
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BotaoVariante {
    Primario,
    Secundario,
    Perigo,
}

#[allow(dead_code)]
pub fn botao(id: &str, label: &str, variante: BotaoVariante) -> impl IntoElement {
    let (bg, fg, bordered) = match variante {
        BotaoVariante::Primario => (0xFFFFFFFF, 0x000000FF, false),
        BotaoVariante::Secundario => (color::SURFACE, color::TEXT_PRIMARY, true),
        BotaoVariante::Perigo => (0xFF5A5FFF, 0x000000FF, false),
    };
    div()
        .id(id.to_string())
        .min_h(px(32.0))
        .px(px(16.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .bg(gpui_kit::rgba(bg))
        .text_size(px(14.0))
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(gpui_kit::rgba(fg))
        .when(bordered, |d| {
            d.border_1().border_color(gpui_kit::rgba(color::BORDER))
        })
        .child(label.to_string())
}

#[allow(dead_code)]
pub(crate) fn url_redimensionada(url: &str, tamanho: u32) -> String {
    match url.rfind('/') {
        Some(i) if url.ends_with(".jpg") => {
            format!("{}/{tamanho}x{tamanho}.jpg", &url[..i])
        }
        _ => url.to_string(),
    }
}

/// A URL canônica da capa fixa: sempre o teto servido de 1280 — uma
/// URL, um arquivo no cache, qualquer que seja o tamanho pintado na
/// tela (o `img` reduz o resto na pintura). Só troca o sufixo
/// `{N}x{N}.jpg`; fora desse padrão volta intacta (inventar URL dá 404
/// e mistura capas distintas sob o mesmo prefixo).
pub(crate) fn url_canonica_1280(url: &str) -> String {
    match url.rfind('/') {
        Some(i) if eh_tamanho_jpg(&url[i + 1..]) => {
            format!("{}/1280x1280.jpg", &url[..i])
        }
        _ => url.to_string(),
    }
}

/// Se `cauda` é um segmento "{lado}x{lado}.jpg" (o tamanho quadrado
/// servido das capas fixas; espelha `eh_tamanho_mp4` dos mp4).
fn eh_tamanho_jpg(cauda: &str) -> bool {
    let Some(base) = cauda.strip_suffix(".jpg") else {
        return false;
    };
    let Some((largura, altura)) = base.split_once('x') else {
        return false;
    };
    !largura.is_empty()
        && !altura.is_empty()
        && largura == altura
        && largura.bytes().all(|b| b.is_ascii_digit())
}

fn truncar_rotulo(texto: &str, maximo: usize) -> String {
    if texto.chars().count() <= maximo {
        texto.to_string()
    } else {
        let mut truncado: String = texto.chars().take(maximo - 1).collect();
        truncado.push('…');
        truncado
    }
}

/// Os pedaços do subtítulo cabendo em `maximo` chars no total: o
/// pedaço que estoura ganha "…" como `truncar_rotulo` fazia com a
/// linha inteira.
fn segmentos_truncados(
    subtitle: &str,
    artists: &[fake::CardArtist],
    maximo: usize,
) -> Vec<fake::Segment> {
    let mut saida = Vec::new();
    let mut usados = 0;
    for segmento in fake::artist_segments(subtitle, artists) {
        let texto = match &segmento {
            fake::Segment::Artist(a) => a.name.clone(),
            fake::Segment::Text(t) => t.clone(),
        };
        let cabem = maximo.saturating_sub(usados);
        if texto.chars().count() <= cabem {
            usados += texto.chars().count();
            saida.push(segmento);
        } else {
            if cabem > 1 {
                let mut cortado: String = texto.chars().take(cabem - 1).collect();
                cortado.push('…');
                saida.push(match segmento {
                    fake::Segment::Artist(a) => fake::Segment::Artist(fake::CardArtist {
                        id: a.id,
                        name: cortado,
                    }),
                    fake::Segment::Text(_) => fake::Segment::Text(cortado),
                });
            }
            break;
        }
    }
    saida
}

/// O subtítulo do cartão: cada artista conhecido é um link que abre a
/// página dele sem disparar o clique do cartão; o resto segue texto.
fn subtitulo_cartao(card: &fake::Card, group: &str, cx: &mut Context<Shell>) -> impl IntoElement {
    let mut linha = h_flex()
        .overflow_hidden()
        .line_clamp(1)
        .text_size(px(12.0))
        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY));
    for (indice, segmento) in segmentos_truncados(&card.subtitle, &card.artists, 30)
        .into_iter()
        .enumerate()
    {
        match segmento {
            fake::Segment::Text(texto) => {
                linha = linha.child(div().child(texto));
            }
            fake::Segment::Artist(artista) => {
                let id = artista.id;
                linha = linha.child(
                    div()
                        // O índice entra no id: o mesmo artista pode
                        // aparecer duas vezes no subtítulo ("A, A").
                        .id(format!("{group}-artista-{id}-{indice}"))
                        .cursor_pointer()
                        .hover(|estilo| estilo.underline())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            // Só o artista abre: o cartão não pode abrir junto.
                            cx.stop_propagation();
                            this.open_artist_by_id(id, cx);
                        }))
                        .child(artista.name),
                );
            }
        }
    }
    linha
}

pub fn cartao(card: &fake::Card, group: &str, cx: &mut Context<Shell>) -> impl IntoElement {
    let video = card.tipo == fake::CardTipo::Video;
    let artist = card.tipo == fake::CardTipo::Artist;
    let cover = match &card.image {
        Some(url) => img(url.clone())
            .size_full()
            .object_fit(ObjectFit::Cover)
            .rounded(if artist { px(88.0) } else { px(8.0) })
            .into_any_element(),
        None => div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(gpui_kit::rgba(color::SURFACE_RAISED))
            .text_size(px(24.0))
            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
            .child(card.title.chars().next().unwrap_or('?').to_string())
            .into_any_element(),
    };
    v_flex()
        .id(group.to_string())
        .group(group.to_string())
        .w(px(176.0))
        .gap(px(8.0))
        .flex_shrink_0()
        .child(
            div()
                .relative()
                .w(px(176.0))
                .h(if video { px(99.0) } else { px(176.0) })
                .rounded(if artist { px(88.0) } else { px(8.0) })
                .overflow_hidden()
                .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                .child(cover)
                .child(
                    div()
                        .absolute()
                        .bottom(px(8.0))
                        .left(px(8.0))
                        .w(px(36.0))
                        .h(px(36.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(gpui_kit::rgba(0xFFFFFFFF))
                        .text_color(gpui_kit::rgba(0x000000FF))
                        .invisible()
                        .group_hover(group.to_string(), |style| style.visible())
                        .child(icon("bx-play", 0x000000FF, 16.0)),
                ),
        )
        .child(
            h_flex()
                .gap(px(6.0))
                .items_center()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .line_clamp(1)
                        .text_size(px(14.0))
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                        .child(truncar_rotulo(&card.title, 24)),
                )
                .when(card.explicito, |this| {
                    this.child(
                        div()
                            .px(px(3.0))
                            .rounded(px(2.0))
                            .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                            .text_size(px(9.0))
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                            .child("E"),
                    )
                }),
        )
        .child(subtitulo_cartao(card, group, cx))
}

#[allow(dead_code)]
// 11 args espelham os campos da linha; agrupar em struct tocaria os
// call sites em shell/mod.rs sem ganho (P00b).
#[allow(clippy::too_many_arguments)]
pub fn linha_faixa(
    idx: usize,
    name: &str,
    artist: Option<&str>,
    mostrar_capa: bool,
    capa_url: Option<&str>,
    duration: &str,
    tocando: bool,
    selecionada: bool,
    curtido: bool,
    track_id: u64,
    cx: &mut Context<Shell>,
) -> impl IntoElement {
    h_flex()
        .id(format!("linha-faixa-{idx}"))
        .w_full()
        .h(px(48.0))
        .items_center()
        .gap(px(12.0))
        .px(px(8.0))
        .rounded(px(8.0))
        .when(tocando, |d| d.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
        .when(selecionada && !tocando, |d| {
            d.bg(gpui_kit::rgba(color::OVERLAY_SELECTED))
        })
        .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
        .child(
            div()
                .w(px(32.0))
                .flex_shrink_0()
                .text_size(px(12.0))
                .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                .child(format!("{:02}", idx + 1)),
        )
        .when(mostrar_capa, |d| {
            d.child(
                div()
                    .w(px(32.0))
                    .h(px(32.0))
                    .flex_shrink_0()
                    .rounded(px(size::RADIUS_SM))
                    .overflow_hidden()
                    .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                    .flex()
                    .items_center()
                    .justify_center()
                    .when_some(capa_url.map(|u| url_redimensionada(u, 80)), |d, url| {
                        d.child(
                            img(url)
                                .size_full()
                                .object_fit(ObjectFit::Cover)
                                .rounded(px(size::RADIUS_SM)),
                        )
                    })
                    .when(capa_url.is_none(), |d| {
                        d.child(icon("bx-music", color::TEXT_MUTED, 16.0))
                    }),
            )
        })
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .text_size(px(14.0))
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(if tocando {
                            gpui_kit::rgba(crate::theme::accent_or_brand(cx))
                        } else {
                            gpui_kit::rgba(color::TEXT_PRIMARY)
                        })
                        .child(name.to_string()),
                )
                .when(artist.is_some(), |d| {
                    d.child(
                        div()
                            .truncate()
                            .text_size(px(12.0))
                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                            .child(artist.unwrap_or_default().to_string()),
                    )
                }),
        )
        .child(
            div()
                .text_size(px(12.0))
                .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                .child(duration.to_string()),
        )
        .child(
            div()
                .id(format!("linha-heart-{idx}"))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    if track_id != 0 {
                        this.alternar_favorito(
                            talune_model::FavoriteItem::Track(talune_model::TrackId(track_id)),
                            cx,
                        );
                    }
                }))
                .child(icon(
                    if curtido {
                        "bx-heart-filled"
                    } else {
                        "bx-heart"
                    },
                    if curtido {
                        crate::theme::accent_or_brand(cx)
                    } else {
                        color::TEXT_SECONDARY
                    },
                    16.0,
                )),
        )
}

#[cfg(test)]
mod canonica_tests {
    use super::*;

    #[test]
    fn url_canonica_1280_fixa_o_teto() {
        assert_eq!(
            url_canonica_1280("https://resources.tidal.com/images/a1b2/c3d4/640x640.jpg"),
            "https://resources.tidal.com/images/a1b2/c3d4/1280x1280.jpg"
        );
        assert_eq!(
            url_canonica_1280("https://resources.tidal.com/images/a1b2/c3d4/80x80.jpg"),
            "https://resources.tidal.com/images/a1b2/c3d4/1280x1280.jpg"
        );
        // Fora do padrão, não inventa: volta como veio — inclusive
        // `.jpg` sem dimensão (era reescrito para 1280 e dava 404).
        assert_eq!(url_canonica_1280("https://x/y.png"), "https://x/y.png");
        assert_eq!(
            url_canonica_1280("https://x/capa.jpg"),
            "https://x/capa.jpg"
        );
        assert_eq!(
            url_canonica_1280("https://x/640x480.jpg"),
            "https://x/640x480.jpg"
        );
        assert_eq!(url_canonica_1280("sem-barra"), "sem-barra");
    }
}
