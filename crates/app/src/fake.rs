//! Dados falsos da Fase V: a Home desenha sem rede, login ou áudio.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub image: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rail {
    pub title: String,
    pub cards: Vec<Card>,
}

pub fn home() -> Vec<Rail> {
    vec![
        Rail {
            title: "Para você".into(),
            cards: vec![
                Card {
                    id: "a1".into(),
                    title: "Hurricane".into(),
                    subtitle: "Álbum · 2024".into(),
                    image: None,
                },
                Card {
                    id: "a2".into(),
                    title: "Meia-Noite em Lisboa".into(),
                    subtitle: "Álbum · 2023".into(),
                    image: None,
                },
                Card {
                    id: "a3".into(),
                    title: "Sinal Verde".into(),
                    subtitle: "Single · 2025".into(),
                    image: None,
                },
                Card {
                    id: "a4".into(),
                    title: "Costa Norte".into(),
                    subtitle: "Álbum · 2022".into(),
                    image: None,
                },
                Card {
                    id: "a5".into(),
                    title: "Vidro Fumê".into(),
                    subtitle: "EP · 2024".into(),
                    image: None,
                },
            ],
        },
        Rail {
            title: "Seleções dos Editores".into(),
            cards: vec![
                Card {
                    id: "b1".into(),
                    title: "Maré Alta".into(),
                    subtitle: "Playlist · TIDAL".into(),
                    image: None,
                },
                Card {
                    id: "b2".into(),
                    title: "Noite Elétrica".into(),
                    subtitle: "Playlist · TIDAL".into(),
                    image: None,
                },
                Card {
                    id: "b3".into(),
                    title: "Acústico Íntimo".into(),
                    subtitle: "Playlist · TIDAL".into(),
                    image: None,
                },
                Card {
                    id: "b4".into(),
                    title: "Horizonte".into(),
                    subtitle: "Álbum · 2025".into(),
                    image: None,
                },
            ],
        },
        Rail {
            title: "Tocadas recentemente".into(),
            cards: vec![
                Card {
                    id: "c1".into(),
                    title: "Hurricane".into(),
                    subtitle: "Álbum · 2024".into(),
                    image: None,
                },
                Card {
                    id: "c2".into(),
                    title: "Deriva".into(),
                    subtitle: "Single · 2021".into(),
                    image: None,
                },
                Card {
                    id: "c3".into(),
                    title: "Farol".into(),
                    subtitle: "Álbum · 2020".into(),
                    image: None,
                },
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
            let (id, title, subtitle, image) = match &card.item {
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
                ),
                ShelfItem::Album(a) => (
                    format!("album-{}", a.id.0),
                    a.title.clone(),
                    a.artists
                        .first()
                        .map(|x| x.name.clone())
                        .unwrap_or_default(),
                    a.cover.as_ref().map(|c| c.url(340, 340)),
                ),
                ShelfItem::Artist(a) => (
                    format!("artist-{}", a.id.0),
                    a.name.clone(),
                    "Artista".into(),
                    a.picture.as_ref().map(|c| c.url(340, 340)),
                ),
                ShelfItem::Playlist(p) => (
                    format!("playlist-{}", p.id),
                    p.title.clone(),
                    p.creator_name.clone().unwrap_or_else(|| "Playlist".into()),
                    p.square_image
                        .as_ref()
                        .or(p.image.as_ref())
                        .map(|c| c.url(340, 340)),
                ),
                ShelfItem::Mix(m) => (
                    format!("mix-{}", m.id.0),
                    m.title.clone(),
                    m.subtitle.clone().unwrap_or_else(|| "Mix".into()),
                    m.image_url.clone(),
                ),
                ShelfItem::Video(v) => (
                    format!("video-{}", v.id.0),
                    v.title.clone(),
                    "Vídeo".into(),
                    v.cover.as_ref().map(|c| c.url(340, 340)),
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

/// Faixas falsas de um álbum (Detail): título, artista, duração.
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
}
