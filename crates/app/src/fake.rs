//! Dados falsos da Fase V: a Home desenha sem rede, login ou áudio.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rail {
    pub title: &'static str,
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
            title: "Para você",
            cards: vec![
                Card {
                    id: "a1",
                    title: "Hurricane",
                    subtitle: "Álbum · 2024",
                },
                Card {
                    id: "a2",
                    title: "Meia-Noite em Lisboa",
                    subtitle: "Álbum · 2023",
                },
                Card {
                    id: "a3",
                    title: "Sinal Verde",
                    subtitle: "Single · 2025",
                },
                Card {
                    id: "a4",
                    title: "Costa Norte",
                    subtitle: "Álbum · 2022",
                },
                Card {
                    id: "a5",
                    title: "Vidro Fumê",
                    subtitle: "EP · 2024",
                },
            ],
        },
        Rail {
            title: "Seleções dos Editores",
            cards: vec![
                Card {
                    id: "b1",
                    title: "Maré Alta",
                    subtitle: "Playlist · TIDAL",
                },
                Card {
                    id: "b2",
                    title: "Noite Elétrica",
                    subtitle: "Playlist · TIDAL",
                },
                Card {
                    id: "b3",
                    title: "Acústico Íntimo",
                    subtitle: "Playlist · TIDAL",
                },
                Card {
                    id: "b4",
                    title: "Horizonte",
                    subtitle: "Álbum · 2025",
                },
            ],
        },
        Rail {
            title: "Tocadas recentemente",
            cards: vec![
                Card {
                    id: "c1",
                    title: "Hurricane",
                    subtitle: "Álbum · 2024",
                },
                Card {
                    id: "c2",
                    title: "Deriva",
                    subtitle: "Single · 2021",
                },
                Card {
                    id: "c3",
                    title: "Farol",
                    subtitle: "Álbum · 2020",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_has_unique_stable_ids() {
        let first = home();
        assert!(first.len() >= 3);
        let mut ids: Vec<&str> = first
            .iter()
            .flat_map(|r| r.cards.iter().map(|c| c.id))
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
