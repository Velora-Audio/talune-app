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

fn cover_url(image: &talune_model::Image) -> String {
    image.url(640, 640)
}

fn cover_url_480(image: &talune_model::Image) -> String {
    image.url(480, 480)
}

fn cover_url_750(image: &talune_model::Image) -> String {
    image.url(750, 750)
}

/// Cartão de um vídeo da busca v2 (mesma forma do trilho de vídeos).
pub fn card_of_video(video: &talune_model::Video) -> Card {
    Card {
        id: format!("video-{}", video.id.0),
        title: video.title.clone(),
        subtitle: video
            .artists
            .iter()
            .map(|a| a.name.clone())
            .collect::<Vec<_>>()
            .join(", "),
        image: video.cover.as_ref().map(cover_url_750),
        tipo: CardTipo::Video,
        explicito: false,
        duration_secs: Some(video.duration_secs),
    }
}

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
                        .map(cover_url),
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
                    a.cover.as_ref().map(cover_url),
                    CardTipo::Album,
                    a.explicit,
                    None,
                ),
                ShelfItem::Artist(a) => (
                    format!("artist-{}", a.id.0),
                    a.name.clone(),
                    "Artista".into(),
                    a.picture.as_ref().map(cover_url_480),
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
                        .map(cover_url_480),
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
                    v.cover.as_ref().map(cover_url_750),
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

/// Converte o resultado real da busca em trilhos por tipo.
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
                image: album.cover.as_ref().map(cover_url),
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
