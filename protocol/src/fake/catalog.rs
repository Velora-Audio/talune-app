use crate::payloads::{
    CatalogItem, CatalogPage, CatalogSection, CollectionFeedEntry, CollectionFeedResult,
    ImageTemplate, Quality,
};
use crate::{audiences, catalog_feeds, item_types, section_kinds, section_layouts};

pub(super) const POPULAR_CURSOR: &str = "cur-popular-1";
pub(super) const PRIVATE_PLAYLIST: &str = "p-private";
pub(super) const DEFAULT_SEED: &str = "seed-0001";

const ARTISTS: [(&str, &str); 5] = [
    ("1001", "Artista Alfa"),
    ("1002", "Artista Beta"),
    ("1003", "Artista Gama"),
    ("1004", "Artista Delta"),
    ("1005", "Artista Épsilon"),
];

fn artist(id: &str, title: &str) -> CatalogItem {
    CatalogItem {
        image_id: Some(format!("art/{id}")),
        ..CatalogItem::new(item_types::ARTIST, id, title)
    }
}

fn artist_by_id(id: &str) -> Option<CatalogItem> {
    ARTISTS
        .iter()
        .find(|(known, _)| *known == id)
        .map(|(id, title)| artist(id, title))
}

pub(super) fn album_one() -> CatalogItem {
    CatalogItem {
        subtitle: Some("Artista Alfa".into()),
        image_id: Some("alb/2001".into()),
        subtype: Some("album".into()),
        release_date: Some("2024-03-01".into()),
        item_count: Some(3),
        artist_id: Some("1001".into()),
        quality: Some(Quality::Lossless),
        ..CatalogItem::new(item_types::ALBUM, "2001", "Álbum Um")
    }
}

fn album_two() -> CatalogItem {
    CatalogItem {
        subtitle: Some("Artista Alfa".into()),
        image_id: Some("alb/2002".into()),
        subtype: Some("ep".into()),
        release_date: Some("2025-06-15".into()),
        item_count: Some(2),
        artist_id: Some("1001".into()),
        ..CatalogItem::new(item_types::ALBUM, "2002", "Álbum Dois")
    }
}

fn album_by_id(id: &str) -> Option<CatalogItem> {
    match id {
        "2001" => Some(album_one()),
        "2002" => Some(album_two()),
        _ => None,
    }
}

fn track(id: &str, title: &str) -> CatalogItem {
    CatalogItem {
        subtitle: Some("Artista Alfa".into()),
        image_id: Some("alb/2001".into()),
        duration_ms: Some(180_000),
        quality: Some(Quality::Lossless),
        artist_id: Some("1001".into()),
        album_id: Some("2001".into()),
        ..CatalogItem::new(item_types::TRACK, id, title)
    }
}

fn numbered(mut item: CatalogItem, number: u32) -> CatalogItem {
    item.track_number = Some(number);
    item.volume_number = Some(1);
    item
}

pub(super) fn track_one() -> CatalogItem {
    CatalogItem {
        explicit: Some(false),
        ..track("3001", "Faixa Um")
    }
}

fn track_two() -> CatalogItem {
    track("3002", "Faixa Dois")
}

fn track_three() -> CatalogItem {
    CatalogItem {
        available: Some(false),
        ..track("3003", "Faixa Três")
    }
}

pub(super) fn video_one() -> CatalogItem {
    CatalogItem {
        subtitle: Some("Artista Alfa".into()),
        image_id: Some("vid/4001".into()),
        duration_ms: Some(210_000),
        artist_id: Some("1001".into()),
        ..CatalogItem::new(item_types::VIDEO, "4001", "Clipe Um")
    }
}

fn public_playlist() -> CatalogItem {
    CatalogItem {
        subtitle: Some("Editorial".into()),
        image_id: Some("pl/0001".into()),
        subtype: Some("editorial".into()),
        item_count: Some(2),
        ..CatalogItem::new(item_types::PLAYLIST, "p-0001", "Playlist Pública")
    }
}

fn private_playlist() -> CatalogItem {
    CatalogItem {
        subtitle: Some("Você".into()),
        image_id: Some("pl/private".into()),
        subtype: Some("user".into()),
        item_count: Some(1),
        ..CatalogItem::new(item_types::PLAYLIST, PRIVATE_PLAYLIST, "Minha Playlist")
    }
}

fn grid(mut section: CatalogSection) -> CatalogSection {
    section.layout = Some(section_layouts::GRID.into());
    section
}

fn list(mut section: CatalogSection) -> CatalogSection {
    section.layout = Some(section_layouts::LIST.into());
    section
}

fn popular(items: Vec<CatalogItem>, next_cursor: Option<&str>) -> CatalogSection {
    let mut section = grid(CatalogSection::new(
        section_kinds::POPULAR_ARTISTS,
        section_kinds::POPULAR_ARTISTS,
        "Artistas populares",
        items,
    ));
    section.next_cursor = next_cursor.map(str::to_owned);
    section.total = Some(5);
    section
}

fn tracks_section(items: Vec<CatalogItem>) -> CatalogSection {
    let mut section = list(CatalogSection::new(
        section_kinds::TRACKS,
        section_kinds::TRACKS,
        "Faixas",
        items,
    ));
    section.total = Some(section.items.len() as u64);
    section
}

fn page(
    sections: Vec<CatalogSection>,
    item: Option<CatalogItem>,
    audience: &str,
    ttl_seconds: u64,
) -> CatalogPage {
    CatalogPage {
        item,
        audience: Some(audience.into()),
        country: Some("BR".into()),
        locale: Some("pt-BR".into()),
        ttl_seconds: Some(ttl_seconds),
        images: Some(ImageTemplate {
            url: "https://images.example/images/{id}/{size}x{size}.jpg".into(),
            sizes: vec![80, 160, 320, 640, 1280],
        }),
        ..CatalogPage::new(sections)
    }
}

fn audience(logged_in: bool) -> &'static str {
    if logged_in {
        audiences::USER
    } else {
        audiences::GUEST
    }
}

pub(super) fn home(logged_in: bool, seed: Option<&str>) -> CatalogPage {
    let made_for_you = if logged_in {
        grid(CatalogSection::new(
            "made_for_you",
            section_kinds::GENERIC,
            "Feito para você",
            vec![private_playlist()],
        ))
    } else {
        grid(CatalogSection::locked(
            "made_for_you",
            section_kinds::GENERIC,
            "Feito para você",
        ))
    };
    let sections = vec![
        popular(
            vec![
                artist("1001", "Artista Alfa"),
                artist("1002", "Artista Beta"),
                artist("1003", "Artista Gama"),
            ],
            Some(POPULAR_CURSOR),
        ),
        grid(CatalogSection::new(
            section_kinds::FEATURED_ALBUMS,
            section_kinds::FEATURED_ALBUMS,
            "Álbuns em destaque",
            vec![album_one(), album_two()],
        )),
        grid(CatalogSection::new(
            section_kinds::FEATURED_PLAYLISTS,
            section_kinds::FEATURED_PLAYLISTS,
            "Playlists em destaque",
            vec![public_playlist()],
        )),
        made_for_you,
    ];
    CatalogPage {
        seed: Some(seed.unwrap_or(DEFAULT_SEED).to_owned()),
        feeds: if logged_in {
            vec![
                catalog_feeds::FOR_YOU.into(),
                catalog_feeds::EDITORIAL.into(),
                catalog_feeds::UPLOADS.into(),
            ]
        } else {
            vec![
                catalog_feeds::FOR_YOU.into(),
                catalog_feeds::EDITORIAL.into(),
            ]
        },
        ..page(sections, None, audience(logged_in), 300)
    }
}

pub(super) fn explore(logged_in: bool, seed: Option<&str>) -> CatalogPage {
    let sections = vec![
        grid(CatalogSection::new(
            "explore.new",
            section_kinds::NEW_RELEASES,
            "Novidades",
            vec![album_two()],
        )),
        list(CatalogSection::new(
            "explore.top",
            section_kinds::TOP_HITS,
            "Mais tocadas",
            vec![track_one(), track_two()],
        )),
        list(CatalogSection::new(
            "explore.videos",
            section_kinds::VIDEOS,
            "Vídeos",
            vec![video_one()],
        )),
    ];
    CatalogPage {
        seed: Some(seed.unwrap_or(DEFAULT_SEED).to_owned()),
        ..page(sections, None, audience(logged_in), 300)
    }
}

pub(super) fn video_page(logged_in: bool, id: &str) -> Option<CatalogPage> {
    let subject = (id == "4001").then(video_one)?;
    Some(page(
        vec![list(CatalogSection::new(
            section_kinds::SIMILAR_VIDEOS,
            section_kinds::SIMILAR_VIDEOS,
            "Vídeos relacionados",
            vec![CatalogItem {
                image_id: Some("vid/4002".into()),
                subtitle: Some("Artista Beta".into()),
                ..CatalogItem::new(item_types::VIDEO, "4002", "Clipe Dois")
            }],
        ))],
        Some(subject),
        audience(logged_in),
        600,
    ))
}

pub(super) fn more(logged_in: bool, cursor: &str) -> Option<CatalogPage> {
    (cursor == POPULAR_CURSOR).then(|| {
        page(
            vec![popular(
                vec![
                    artist("1004", "Artista Delta"),
                    artist("1005", "Artista Épsilon"),
                ],
                None,
            )],
            None,
            audience(logged_in),
            300,
        )
    })
}

fn mix_item(id: &str, title: &str) -> CatalogItem {
    CatalogItem {
        subtitle: Some("Artista Alfa, Artista Beta".into()),
        image_id: Some("t:00112233445566778899aabbccddeeff".into()),
        subtype: Some("mix".into()),
        ..CatalogItem::new(item_types::PLAYLIST, id, title)
    }
}

pub(super) fn mixes(cursor: Option<&str>) -> Option<CatalogPage> {
    let (items, next_cursor) = match cursor {
        None => (vec![mix_item("mix-0001", "Meu Mix 1")], Some("cur-mixes-2")),
        Some("cur-mixes-2") => (vec![mix_item("mix-0002", "Meu Mix 2")], None),
        Some(_) => return None,
    };
    let mut section = grid(CatalogSection::new(
        "mod-my-mixes",
        section_kinds::MIX_LIST,
        "Seus mixes",
        items,
    ));
    section.next_cursor = next_cursor.map(str::to_owned);
    section.total = Some(2);
    Some(page(vec![section], None, audiences::USER, 300))
}

pub(super) fn feed(limit: u32) -> CollectionFeedResult {
    let single = CatalogItem {
        subtype: Some("single".into()),
        ..album_two()
    };
    let entries = vec![
        CollectionFeedEntry {
            occurred_at: "2026-11-01".into(),
            seen: false,
            item: album_one(),
        },
        CollectionFeedEntry {
            occurred_at: "2026-10-20".into(),
            seen: true,
            item: single,
        },
        CollectionFeedEntry {
            occurred_at: "2026-10-01".into(),
            seen: false,
            item: mix_item("mix-0001", "Meu Mix 1"),
        },
    ];
    CollectionFeedResult {
        entries: entries.into_iter().take(limit as usize).collect(),
        unseen_total: 2,
        images: None,
    }
}

pub(super) fn artist_page(logged_in: bool, id: &str, saved: bool) -> Option<CatalogPage> {
    let mut subject = artist_by_id(id)?;
    subject.saved = logged_in.then_some(saved);
    let sections = if id == "1001" {
        subject.followers = Some(12345);
        subject.description = Some("Artista fictício para testes do contrato.".into());
        vec![
            list(CatalogSection::new(
                section_kinds::TOP_TRACKS,
                section_kinds::TOP_TRACKS,
                "Músicas populares",
                vec![track_one(), track_two(), track_three()],
            )),
            grid(CatalogSection::new(
                section_kinds::ALBUMS,
                section_kinds::ALBUMS,
                "Álbuns",
                vec![album_one(), album_two()],
            )),
            grid(CatalogSection::new(
                section_kinds::LATEST_RELEASE,
                section_kinds::LATEST_RELEASE,
                "Lançamento recente",
                vec![album_two()],
            )),
            grid(CatalogSection::new(
                section_kinds::SIMILAR_ARTISTS,
                section_kinds::SIMILAR_ARTISTS,
                "Artistas relacionados",
                vec![
                    artist("1002", "Artista Beta"),
                    artist("1003", "Artista Gama"),
                ],
            )),
            list(CatalogSection::new(
                section_kinds::VIDEOS,
                section_kinds::VIDEOS,
                "Vídeos",
                vec![video_one()],
            )),
        ]
    } else {
        Vec::new()
    };
    Some(page(sections, Some(subject), audience(logged_in), 600))
}

pub(super) fn album_page(logged_in: bool, id: &str) -> Option<CatalogPage> {
    let mut subject = album_by_id(id)?;
    let sections = if id == "2001" {
        subject.duration_ms = Some(540_000);
        subject.description = Some("Álbum fictício para testes do contrato.".into());
        vec![tracks_section(vec![
            numbered(track_one(), 1),
            numbered(track_two(), 2),
            numbered(track_three(), 3),
        ])]
    } else {
        Vec::new()
    };
    Some(page(sections, Some(subject), audience(logged_in), 600))
}

pub(super) fn library(kind: &str, sort: &str) -> Option<Vec<CatalogItem>> {
    let mut items = match kind {
        crate::library_kinds::ALBUMS => vec![album_one(), album_two()],
        crate::library_kinds::ARTISTS => ARTISTS
            .iter()
            .map(|(id, title)| artist(id, title))
            .collect(),
        crate::library_kinds::TRACKS | crate::library_kinds::FAVORITES => {
            vec![track_one(), track_two(), track_three()]
        }
        crate::library_kinds::PLAYLISTS => vec![public_playlist(), private_playlist()],
        crate::library_kinds::MIXES => vec![CatalogItem {
            subtype: Some("mix".into()),
            ..private_playlist()
        }],
        crate::library_kinds::VIDEOS => vec![video_one()],
        _ => return None,
    };
    match sort {
        crate::library_sorts::ALPHABETICAL => items.sort_by(|left, right| {
            left.title
                .to_lowercase()
                .cmp(&right.title.to_lowercase())
                .then_with(|| left.id.cmp(&right.id))
        }),
        crate::library_sorts::RELEASE => items.sort_by(|left, right| {
            right
                .release_date
                .cmp(&left.release_date)
                .then_with(|| left.title.cmp(&right.title))
        }),
        crate::library_sorts::ARTIST => items.sort_by(|left, right| {
            left.subtitle
                .as_deref()
                .unwrap_or(&left.title)
                .to_lowercase()
                .cmp(
                    &right
                        .subtitle
                        .as_deref()
                        .unwrap_or(&right.title)
                        .to_lowercase(),
                )
                .then_with(|| left.title.cmp(&right.title))
        }),
        _ => {}
    }
    Some(items)
}

pub(super) fn scoped_tracks(kind: &str) -> Option<(Vec<i64>, crate::payloads::QueueSource)> {
    let library_kind = match kind {
        crate::queue_scope_kinds::TRACKS => crate::library_kinds::TRACKS,
        crate::queue_scope_kinds::FAVORITES => crate::library_kinds::FAVORITES,
        crate::queue_scope_kinds::ALBUMS => crate::library_kinds::TRACKS,
        crate::queue_scope_kinds::ARTISTS => crate::library_kinds::ARTISTS,
        crate::queue_scope_kinds::PLAYLISTS => crate::library_kinds::PLAYLISTS,
        _ => return None,
    };
    let items = match kind {
        crate::queue_scope_kinds::ALBUMS => playlist_tracks_fixture(),
        crate::queue_scope_kinds::PLAYLISTS => playlist_tracks_fixture(),
        crate::queue_scope_kinds::ARTISTS => artist_tracks_fixture(),
        _ => library(library_kind, crate::library_sorts::ADDED),
    }?;
    let ids: Vec<i64> = items
        .iter()
        .filter(|item| item.is_available())
        .filter_map(|item| item.track_id())
        .take(100)
        .collect();
    let source = match kind {
        crate::queue_scope_kinds::ALBUMS => crate::payloads::QueueSource {
            kind: crate::queue_source_kinds::ALBUM.into(),
            title: "Álbum Um".into(),
            item_type: Some(crate::item_types::ALBUM.into()),
            item_id: Some("2001".into()),
        },
        crate::queue_scope_kinds::ARTISTS => crate::payloads::QueueSource {
            kind: crate::queue_source_kinds::ARTIST.into(),
            title: "Artista Alfa".into(),
            item_type: Some(crate::item_types::ARTIST.into()),
            item_id: Some("1001".into()),
        },
        crate::queue_scope_kinds::PLAYLISTS => crate::payloads::QueueSource {
            kind: crate::queue_source_kinds::PLAYLIST.into(),
            title: "Playlist Pública".into(),
            item_type: Some(crate::item_types::PLAYLIST.into()),
            item_id: Some("p-0001".into()),
        },
        _ => crate::payloads::QueueSource {
            kind: crate::queue_source_kinds::LIBRARY.into(),
            title: "Músicas".into(),
            item_type: None,
            item_id: None,
        },
    };
    if ids.is_empty() {
        None
    } else {
        Some((ids, source))
    }
}

fn playlist_tracks_fixture() -> Option<Vec<CatalogItem>> {
    Some(vec![track_one(), track_two()])
}

fn artist_tracks_fixture() -> Option<Vec<CatalogItem>> {
    Some(vec![track_one(), track_two(), track_three()])
}

pub(super) enum PlaylistLookup {
    Found(Box<CatalogPage>),
    NeedsSession,
    Missing,
}

pub(super) fn playlist_page(logged_in: bool, id: &str) -> PlaylistLookup {
    match id {
        "p-0001" => {
            let mut subject = public_playlist();
            subject.description = Some("Playlist fictícia para testes do contrato.".into());
            PlaylistLookup::Found(Box::new(page(
                vec![tracks_section(vec![track_one(), track_two()])],
                Some(subject),
                audience(logged_in),
                600,
            )))
        }
        PRIVATE_PLAYLIST if logged_in => PlaylistLookup::Found(Box::new(page(
            vec![tracks_section(vec![track_one()])],
            Some(private_playlist()),
            audience(logged_in),
            600,
        ))),
        PRIVATE_PLAYLIST => PlaylistLookup::NeedsSession,
        _ => PlaylistLookup::Missing,
    }
}
