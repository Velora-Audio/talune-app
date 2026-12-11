//! Dados falsos da Fase V: a Home desenha sem rede, login ou áudio.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub id: String,
    pub title: String,
    pub subtitle: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rail {
    pub title: String,
    pub cards: Vec<Card>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub duration: &'static str,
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
                },
                Card {
                    id: "a2".into(),
                    title: "Meia-Noite em Lisboa".into(),
                    subtitle: "Álbum · 2023".into(),
                },
                Card {
                    id: "a3".into(),
                    title: "Sinal Verde".into(),
                    subtitle: "Single · 2025".into(),
                },
                Card {
                    id: "a4".into(),
                    title: "Costa Norte".into(),
                    subtitle: "Álbum · 2022".into(),
                },
                Card {
                    id: "a5".into(),
                    title: "Vidro Fumê".into(),
                    subtitle: "EP · 2024".into(),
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
                },
                Card {
                    id: "b2".into(),
                    title: "Noite Elétrica".into(),
                    subtitle: "Playlist · TIDAL".into(),
                },
                Card {
                    id: "b3".into(),
                    title: "Acústico Íntimo".into(),
                    subtitle: "Playlist · TIDAL".into(),
                },
                Card {
                    id: "b4".into(),
                    title: "Horizonte".into(),
                    subtitle: "Álbum · 2025".into(),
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
                },
                Card {
                    id: "c2".into(),
                    title: "Deriva".into(),
                    subtitle: "Single · 2021".into(),
                },
                Card {
                    id: "c3".into(),
                    title: "Farol".into(),
                    subtitle: "Álbum · 2020".into(),
                },
            ],
        },
    ]
}

pub fn tracks(count: usize) -> Vec<Track> {
    (0..count)
        .map(|i| Track {
            id: format!("track-{i}"),
            title: format!("Faixa {}", i + 1),
            artist: "Artista Falso".to_string(),
            duration: "3:42",
        })
        .collect()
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
            let (id, title, subtitle) = match &card.item {
                ShelfItem::Track(t) => (
                    format!("track-{}", t.id.0),
                    t.title.clone(),
                    t.artists
                        .first()
                        .map(|a| a.name.clone())
                        .unwrap_or_default(),
                ),
                ShelfItem::Album(a) => (
                    format!("album-{}", a.id.0),
                    a.title.clone(),
                    a.artists
                        .first()
                        .map(|x| x.name.clone())
                        .unwrap_or_default(),
                ),
                ShelfItem::Artist(a) => (
                    format!("artist-{}", a.id.0),
                    a.name.clone(),
                    "Artista".into(),
                ),
                ShelfItem::Playlist(p) => (
                    format!("playlist-{}", p.id),
                    p.title.clone(),
                    p.creator_name.clone().unwrap_or_else(|| "Playlist".into()),
                ),
                ShelfItem::Mix(m) => (
                    format!("mix-{}", m.id.0),
                    m.title.clone(),
                    m.subtitle.clone().unwrap_or_else(|| "Mix".into()),
                ),
                ShelfItem::Video(v) => {
                    (format!("video-{}", v.id.0), v.title.clone(), "Vídeo".into())
                }
                _ => continue,
            };
            if title.is_empty() {
                continue;
            }
            cards.push(Card {
                id,
                title,
                subtitle,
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
    fn tracks_have_unique_ids() {
        let list = tracks(1000);
        assert_eq!(list.len(), 1000);
        assert_eq!(list[0].id, "track-0");
        assert_eq!(list[999].id, "track-999");
    }
}
