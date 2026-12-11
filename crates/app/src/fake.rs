//! Dados falsos da Fase V: a Home desenha sem rede, login ou áudio.

/// Tipo visual do cartão (espelha `TipoCartao` do Svelte): decide a forma
/// da capa — artista redonda, vídeo 16:9, resto quadrada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardTipo {
    Album,
    Artist,
    Playlist,
    Track,
    Video,
    Mix,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub image: Option<String>,
    pub tipo: CardTipo,
    pub explicito: bool,
    /// Duração em segundos quando o cartão é faixa/vídeo; `None` nos demais.
    pub duration_secs: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rail {
    pub title: String,
    pub cards: Vec<Card>,
}

fn card(
    id: &str,
    title: &str,
    subtitle: &str,
    tipo: CardTipo,
    explicito: bool,
    duration_secs: Option<u32>,
) -> Card {
    Card {
        id: id.into(),
        title: title.into(),
        subtitle: subtitle.into(),
        image: None,
        tipo,
        explicito,
        duration_secs,
    }
}

pub fn home() -> Vec<Rail> {
    use CardTipo::*;
    vec![
        Rail {
            title: "Para você".into(),
            cards: vec![
                card("a1", "Hurricane", "Álbum · 2024", Album, true, None),
                card(
                    "a2",
                    "Meia-Noite em Lisboa",
                    "Álbum · 2023",
                    Album,
                    false,
                    None,
                ),
                card("a3", "Sinal Verde", "Single · 2025", Album, false, None),
                card("a4", "Costa Norte", "Álbum · 2022", Album, false, None),
                card("a5", "Vidro Fumê", "EP · 2024", Album, false, None),
            ],
        },
        Rail {
            title: "Seleções dos Editores".into(),
            cards: vec![
                card("b1", "Maré Alta", "Playlist · TIDAL", Playlist, false, None),
                card(
                    "b2",
                    "Noite Elétrica",
                    "Playlist · TIDAL",
                    Playlist,
                    false,
                    None,
                ),
                card(
                    "b3",
                    "Acústico Íntimo",
                    "Playlist · TIDAL",
                    Playlist,
                    false,
                    None,
                ),
                card("b4", "Horizonte", "Artista", Artist, false, None),
            ],
        },
        Rail {
            title: "Tocadas recentemente".into(),
            cards: vec![
                card("c1", "Hurricane", "Álbum · 2024", Album, false, None),
                card("c2", "Deriva", "Single · 2021", Track, false, Some(214)),
                card("c3", "Farol", "Álbum · 2020", Track, false, Some(187)),
                card(
                    "c4",
                    "Maré Alta (Clipe)",
                    "Vídeo · 2024",
                    Video,
                    false,
                    Some(243),
                ),
            ],
        },
    ]
}

/// Converte as prateleiras reais da Home (`TidalApi::home`) nos trilhos
/// que a shell desenha. Itens sem título legível são pulados; prateleira
/// sem cartões some. `Promo`/`Shortcut`/`PageLink`/`Unknown` ficam fora
/// nesta fase.
pub fn rails_from_shelves(shelves: Vec<talune_model::Shelf>) -> Vec<Rail> {
    use talune_model::ShelfItem;
    let mut rails = Vec::new();
    for shelf in shelves {
        let mut cards = Vec::new();
        for card in &shelf.items {
            let (id, title, subtitle, image, tipo, explicito, duration_secs) = match &card.item {
                ShelfItem::Track(t) => (
                    format!("track-{}", t.id.0),
                    t.title.clone(),
                    t.artists
                        .first()
                        .map(|a| a.name.clone())
                        .unwrap_or_default(),
                    t.album
                        .as_ref()
                        .and_then(|a| a.cover.as_ref())
                        .map(|c| c.url(340, 340)),
                    CardTipo::Track,
                    t.explicit,
                    Some(t.duration_secs),
                ),
                ShelfItem::Album(a) => (
                    format!("album-{}", a.id.0),
                    a.title.clone(),
                    a.artists
                        .first()
                        .map(|x| x.name.clone())
                        .unwrap_or_default(),
                    a.cover.as_ref().map(|c| c.url(340, 340)),
                    CardTipo::Album,
                    a.explicit,
                    None,
                ),
                ShelfItem::Artist(a) => (
                    format!("artist-{}", a.id.0),
                    a.name.clone(),
                    "Artista".into(),
                    a.picture.as_ref().map(|c| c.url(340, 340)),
                    CardTipo::Artist,
                    false,
                    None,
                ),
                ShelfItem::Playlist(p) => (
                    format!("playlist-{}", p.id),
                    p.title.clone(),
                    p.creator_name.clone().unwrap_or_else(|| "Playlist".into()),
                    p.square_image
                        .as_ref()
                        .or(p.image.as_ref())
                        .map(|c| c.url(340, 340)),
                    CardTipo::Playlist,
                    false,
                    None,
                ),
                ShelfItem::Mix(m) => (
                    format!("mix-{}", m.id.0),
                    m.title.clone(),
                    m.subtitle.clone().unwrap_or_else(|| "Mix".into()),
                    m.image_url.clone(),
                    CardTipo::Mix,
                    false,
                    None,
                ),
                ShelfItem::Video(v) => (
                    format!("video-{}", v.id.0),
                    v.title.clone(),
                    "Vídeo".into(),
                    v.cover.as_ref().map(|c| c.url(340, 340)),
                    CardTipo::Video,
                    false,
                    Some(v.duration_secs),
                ),
                _ => continue,
            };
            if title.is_empty() {
                continue;
            }
            cards.push(Card {
                id,
                title,
                subtitle,
                image,
                tipo,
                explicito,
                duration_secs,
            });
        }
        if !cards.is_empty() {
            rails.push(Rail {
                title: shelf.title.unwrap_or_else(|| "Para você".into()),
                cards,
            });
        }
    }
    rails
}

/// Faixas falsas de um álbum (Detail/Fila enquanto não há Detail real).
pub fn album_tracks() -> Vec<(String, String, String)> {
    (1..=12)
        .map(|i| {
            (
                format!("Faixa {i}"),
                "Artista Falso".to_string(),
                "3:42".to_string(),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_has_unique_stable_ids() {
        let first = home();
        assert!(first.len() >= 3);
        let mut ids: Vec<&String> = first
            .iter()
            .flat_map(|r| r.cards.iter().map(|c| &c.id))
            .collect();
        let total = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), total, "ids de card devem ser únicos");
        assert_eq!(home(), first, "dados falsos devem ser estáveis");
    }

    #[test]
    fn home_covers_artist_and_video_tipos() {
        let tipos: Vec<CardTipo> = home()
            .iter()
            .flat_map(|r| r.cards.iter().map(|c| c.tipo))
            .collect();
        assert!(tipos.contains(&CardTipo::Artist));
        assert!(tipos.contains(&CardTipo::Video));
        assert!(tipos.contains(&CardTipo::Track));
        assert!(tipos.contains(&CardTipo::Album));
    }
}

/// Converte o resultado real da busca em trilhos por tipo.
pub fn rails_from_search(results: talune_model::SearchResults) -> Vec<Rail> {
    let mut rails = Vec::new();
    let mut push = |title: &str, cards: Vec<Card>| {
        if !cards.is_empty() {
            rails.push(Rail {
                title: title.into(),
                cards,
            });
        }
    };
    push(
        "Músicas",
        results
            .tracks
            .items
            .iter()
            .map(|t| Card {
                id: format!("track-{}", t.id.0),
                title: t.title.clone(),
                subtitle: t
                    .artists
                    .first()
                    .map(|a| a.name.clone())
                    .unwrap_or_default(),
                image: t
                    .album
                    .as_ref()
                    .and_then(|a| a.cover.as_ref())
                    .map(|c| c.url(340, 340)),
                tipo: CardTipo::Track,
                explicito: t.explicit,
                duration_secs: Some(t.duration_secs),
            })
            .collect(),
    );
    push(
        "Álbuns",
        results
            .albums
            .items
            .iter()
            .map(|a| Card {
                id: format!("album-{}", a.id.0),
                title: a.title.clone(),
                subtitle: a
                    .artists
                    .first()
                    .map(|x| x.name.clone())
                    .unwrap_or_default(),
                image: a.cover.as_ref().map(|c| c.url(340, 340)),
                tipo: CardTipo::Album,
                explicito: a.explicit,
                duration_secs: None,
            })
            .collect(),
    );
    push(
        "Artistas",
        results
            .artists
            .items
            .iter()
            .map(|a| Card {
                id: format!("artist-{}", a.id.0),
                title: a.name.clone(),
                subtitle: "Artista".into(),
                image: a.picture.as_ref().map(|c| c.url(340, 340)),
                tipo: CardTipo::Artist,
                explicito: false,
                duration_secs: None,
            })
            .collect(),
    );
    push(
        "Playlists",
        results
            .playlists
            .items
            .iter()
            .map(|p| Card {
                id: format!("playlist-{}", p.id),
                title: p.title.clone(),
                subtitle: p.creator_name.clone().unwrap_or_else(|| "Playlist".into()),
                image: p
                    .square_image
                    .as_ref()
                    .or(p.image.as_ref())
                    .map(|c| c.url(340, 340)),
                tipo: CardTipo::Playlist,
                explicito: false,
                duration_secs: None,
            })
            .collect(),
    );
    rails
}

/// Agrupa o feed real nos 3 grupos do Svelte (Este mês / Mês passado / Anteriores).
/// O mês de referência é o da entrada mais recente (o feed vem do mais novo).
pub fn rails_from_feed(feed: talune_model::Feed) -> Vec<Rail> {
    use talune_model::FeedItem;
    fn month_key(date: &str) -> Option<i64> {
        let y: i64 = date.get(0..4)?.parse().ok()?;
        let m: i64 = date.get(5..7)?.parse().ok()?;
        Some(y * 12 + m)
    }
    let reference = feed.entries.iter().filter_map(|e| month_key(&e.date)).max();
    let mut groups: Vec<(String, Vec<Card>)> = vec![
        ("Este mês".into(), Vec::new()),
        ("Mês passado".into(), Vec::new()),
        ("Anteriores".into(), Vec::new()),
    ];
    for entry in &feed.entries {
        let idx = match (reference, month_key(&entry.date)) {
            (Some(r), Some(k)) if k == r => 0,
            (Some(r), Some(k)) if k == r - 1 => 1,
            _ => 2,
        };
        let card = match &entry.item {
            FeedItem::Release { album, .. } => Card {
                id: format!("album-{}", album.id.0),
                title: album.title.clone(),
                subtitle: album
                    .artists
                    .first()
                    .map(|x| x.name.clone())
                    .unwrap_or_default(),
                image: album.cover.as_ref().map(|c| c.url(340, 340)),
                tipo: CardTipo::Album,
                explicito: album.explicit,
                duration_secs: None,
            },
            FeedItem::Mix(m) => Card {
                id: format!("mix-{}", m.id.0),
                title: m.title.clone(),
                subtitle: m.subtitle.clone().unwrap_or_else(|| "Mix".into()),
                image: m.image_url.clone(),
                tipo: CardTipo::Mix,
                explicito: false,
                duration_secs: None,
            },
        };
        groups[idx].1.push(card);
    }
    groups
        .into_iter()
        .filter(|(_, cards)| !cards.is_empty())
        .map(|(title, cards)| Rail { title, cards })
        .collect()
}
