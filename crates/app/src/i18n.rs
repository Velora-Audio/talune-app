//! Strings da interface por idioma. As chaves seguem o dicionário
//! Svelte (`rail.*`, busca, entrar); pt-BR é o idioma do autor.

use crate::settings::Locale;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RailStrings {
    pub music: &'static str,
    pub explore: &'static str,
    pub feed: &'static str,
    pub collection: &'static str,
    pub playlists: &'static str,
    pub recently: &'static str,
    pub search: &'static str,
    pub sign_in: &'static str,
    pub tracks: &'static str,
    pub settings: &'static str,
    pub recent_additions: &'static str,
    pub artists: &'static str,
    pub albums: &'static str,
    pub mixes: &'static str,
    pub downloads: &'static str,
    pub for_you: &'static str,
    pub editorial: &'static str,
}

pub fn rail(locale: Locale) -> RailStrings {
    match locale {
        Locale::PtBr => RailStrings {
            music: "Música",
            explore: "Explorar",
            feed: "Feed",
            collection: "Coleção",
            playlists: "Playlists",
            recently: "Tocados recentemente",
            search: "Buscar músicas, álbuns, artistas…",
            sign_in: "Entrar",
            tracks: "Músicas",
            settings: "Ajustes",
            recent_additions: "Adições recentes",
            artists: "Artistas",
            albums: "Álbuns",
            mixes: "Mixes",
            downloads: "Baixados",
            for_you: "Para você",
            editorial: "Seleções dos Editores",
        },
        Locale::En => RailStrings {
            music: "Music",
            explore: "Explore",
            feed: "Feed",
            collection: "Collection",
            playlists: "Playlists",
            recently: "Recently played",
            search: "Search music, albums, artists…",
            sign_in: "Sign in",
            tracks: "Tracks",
            settings: "Settings",
            recent_additions: "Recent additions",
            artists: "Artists",
            albums: "Albums",
            mixes: "Mixes",
            downloads: "Downloads",
            for_you: "For you",
            editorial: "Editorial",
        },
        Locale::Es => RailStrings {
            music: "Música",
            explore: "Explorar",
            feed: "Feed",
            collection: "Colección",
            playlists: "Playlists",
            recently: "Escuchados recientemente",
            search: "Buscar música, álbumes, artistas…",
            sign_in: "Iniciar sesión",
            tracks: "Canciones",
            settings: "Ajustes",
            recent_additions: "Adições recentes",
            artists: "Artistas",
            albums: "Álbuns",
            mixes: "Mixes",
            downloads: "Baixados",
            for_you: "Para você",
            editorial: "Seleções dos Editores",
        },
    }
}

pub fn locale_name(locale: Locale) -> &'static str {
    match locale {
        Locale::PtBr => "Português (Brasil)",
        Locale::En => "English",
        Locale::Es => "Español",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_switches_strings() {
        assert_eq!(rail(Locale::PtBr).collection, "Coleção");
        assert_eq!(rail(Locale::En).collection, "Collection");
        assert_eq!(rail(Locale::Es).collection, "Colección");
        assert_ne!(rail(Locale::PtBr).search, rail(Locale::En).search);
    }
}
