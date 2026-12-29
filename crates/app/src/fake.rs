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
    /// Os artistas creditados no cartão: cada nome achado no subtítulo
    /// vira um link para a página do artista.
    pub artists: Vec<CardArtist>,
}

/// Um artista creditado num cartão de trilho: o id abre a página dele.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardArtist {
    pub id: u64,
    pub name: String,
}

/// Um pedaço do subtítulo do cartão: nome de artista vira link, o
/// resto segue texto puro.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Segment {
    Artist(CardArtist),
    Text(String),
}

/// Os `ArtistRef` do modelo na forma que o cartão guarda.
pub fn card_artists(refs: &[talune_model::ArtistRef]) -> Vec<CardArtist> {
    refs.iter()
        .map(|a| CardArtist {
            id: a.id.0,
            name: a.name.clone(),
        })
        .collect()
}

/// Parte o subtítulo nos nomes conhecidos de `artists`, da esquerda
/// para a direita: cada nome achado vira `Segment::Artist` e o que
/// sobra entre eles vira `Segment::Text` (separadores como ", " e " & ",
/// nomes desconhecidos e a falta de artistas caem em texto).
pub fn artist_segments(subtitle: &str, artists: &[CardArtist]) -> Vec<Segment> {
    let mut nomes: Vec<&CardArtist> = artists.iter().filter(|a| !a.name.is_empty()).collect();
    // Nome maior primeiro: "Ana" não engole o prefixo de "Anaïs".
    nomes.sort_by_key(|a| std::cmp::Reverse(a.name.len()));
    let mut segmentos = Vec::new();
    let mut texto = String::new();
    let mut resto = subtitle;
    while !resto.is_empty() {
        if let Some(achado) = nomes.iter().find(|a| resto.starts_with(a.name.as_str())) {
            if !texto.is_empty() {
                segmentos.push(Segment::Text(std::mem::take(&mut texto)));
            }
            segmentos.push(Segment::Artist((*achado).clone()));
            resto = &resto[achado.name.len()..];
        } else {
            let proximo = resto.chars().next().unwrap_or('?');
            texto.push(proximo);
            resto = &resto[proximo.len_utf8()..];
        }
    }
    if !texto.is_empty() {
        segmentos.push(Segment::Text(texto));
    }
    segmentos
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
        artists: card_artists(&video.artists),
    }
}

pub fn rails_from_shelves(shelves: Vec<talune_model::Shelf>) -> Vec<Rail> {
    use talune_model::ShelfItem;
    let mut rails = Vec::new();
    for shelf in shelves {
        let mut cards = Vec::new();
        for card in &shelf.items {
            let (id, title, subtitle, image, tipo, explicito, duration_secs, artists) =
                match &card.item {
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
                        card_artists(&t.artists),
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
                        card_artists(&a.artists),
                    ),
                    ShelfItem::Artist(a) => (
                        format!("artist-{}", a.id.0),
                        a.name.clone(),
                        "Artista".into(),
                        a.picture.as_ref().map(cover_url_480),
                        CardTipo::Artist,
                        false,
                        None,
                        Vec::new(),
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
                        Vec::new(),
                    ),
                    ShelfItem::Mix(m) => (
                        format!("mix-{}", m.id.0),
                        m.title.clone(),
                        m.subtitle.clone().unwrap_or_else(|| "Mix".into()),
                        m.image_url.clone(),
                        CardTipo::Mix,
                        false,
                        None,
                        Vec::new(),
                    ),
                    ShelfItem::Video(v) => (
                        format!("video-{}", v.id.0),
                        v.title.clone(),
                        "Vídeo".into(),
                        v.cover.as_ref().map(cover_url_750),
                        CardTipo::Video,
                        false,
                        Some(v.duration_secs),
                        Vec::new(),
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
                artists,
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
mod tests_segmentos_artista {
    use super::*;

    fn artista(id: u64, nome: &str) -> CardArtist {
        CardArtist {
            id,
            name: nome.to_string(),
        }
    }

    #[test]
    fn um_artista() {
        let segmentos = artist_segments("Daft Punk", &[artista(1, "Daft Punk")]);
        assert_eq!(segmentos, vec![Segment::Artist(artista(1, "Daft Punk"))]);
    }

    #[test]
    fn varios_artistas_virgula_e_e_comercial() {
        let artistas = vec![artista(1, "A"), artista(2, "B"), artista(3, "C")];
        let segmentos = artist_segments("A, B & C", &artistas);
        assert_eq!(
            segmentos,
            vec![
                Segment::Artist(artista(1, "A")),
                Segment::Text(", ".to_string()),
                Segment::Artist(artista(2, "B")),
                Segment::Text(" & ".to_string()),
                Segment::Artist(artista(3, "C")),
            ]
        );
    }

    #[test]
    fn nome_desconhecido_fica_texto() {
        let segmentos = artist_segments("Anitta & Desconhecido", &[artista(7, "Anitta")]);
        assert_eq!(
            segmentos,
            vec![
                Segment::Artist(artista(7, "Anitta")),
                Segment::Text(" & Desconhecido".to_string()),
            ]
        );
    }

    #[test]
    fn sem_artistas_devolve_texto_puro() {
        let segmentos = artist_segments("Só um texto", &[]);
        assert_eq!(segmentos, vec![Segment::Text("Só um texto".to_string())]);
    }

    #[test]
    fn nomes_repetidos_nao_quebram() {
        let segmentos = artist_segments("A, A", &[artista(1, "A")]);
        assert_eq!(
            segmentos,
            vec![
                Segment::Artist(artista(1, "A")),
                Segment::Text(", ".to_string()),
                Segment::Artist(artista(1, "A")),
            ]
        );
    }
}
