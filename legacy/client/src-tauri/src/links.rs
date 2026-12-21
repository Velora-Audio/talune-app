const TIPOS: [&str; 6] = ["track", "album", "artist", "playlist", "mix", "video"];
const ESQUEMA: &str = "tidal://";
const TAMANHO_MAXIMO_ID: usize = 64;

pub fn rota_do_link(link: &str) -> Option<String> {
    let resto = link.strip_prefix(ESQUEMA)?;
    let sem_query = resto.split(['?', '#']).next().unwrap_or("");
    let mut segmentos = sem_query.split('/').filter(|segmento| !segmento.is_empty());
    let tipo = segmentos.next()?;
    let id = segmentos.next()?;
    if !TIPOS.contains(&tipo) || !id_valido(id) {
        return None;
    }
    Some(format!("/detail/{id}?tipo={tipo}"))
}

fn id_valido(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= TAMANHO_MAXIMO_ID
        && id
            .chars()
            .all(|caractere| caractere.is_ascii_alphanumeric() || caractere == '-')
}

#[cfg(test)]
mod tests {
    use super::rota_do_link;

    #[test]
    fn maps_each_known_kind_to_the_detail_route() {
        for tipo in ["track", "album", "artist", "playlist", "mix", "video"] {
            assert_eq!(
                rota_do_link(&format!("tidal://{tipo}/123")),
                Some(format!("/detail/123?tipo={tipo}"))
            );
        }
    }

    #[test]
    fn accepts_the_triple_slash_form_and_playlist_uuids() {
        assert_eq!(
            rota_do_link("tidal:///playlist/0e4a1b2c-1111-4222-8333-444455556666"),
            Some(String::from(
                "/detail/0e4a1b2c-1111-4222-8333-444455556666?tipo=playlist"
            ))
        );
    }

    #[test]
    fn drops_the_query_string_and_trailing_segments() {
        assert_eq!(
            rota_do_link("tidal://album/77/credits?foo=bar#x"),
            Some(String::from("/detail/77?tipo=album"))
        );
        assert_eq!(
            rota_do_link("tidal://track/9?autoplay=true"),
            Some(String::from("/detail/9?tipo=track"))
        );
    }

    #[test]
    fn rejects_other_schemes_and_unknown_kinds() {
        assert_eq!(rota_do_link("https://tidal.com/track/1"), None);
        assert_eq!(rota_do_link("talune://track/1"), None);
        assert_eq!(rota_do_link("tidal://search/1"), None);
        assert_eq!(rota_do_link("tidal://TRACK/1"), None);
    }

    #[test]
    fn rejects_missing_or_unsafe_ids() {
        assert_eq!(rota_do_link("tidal://track"), None);
        assert_eq!(rota_do_link("tidal://track/"), None);
        assert_eq!(rota_do_link("tidal://track/1%2F..%2F"), None);
        assert_eq!(rota_do_link("tidal://track/a b"), None);
        assert_eq!(rota_do_link("tidal://track/../../etc"), None);
        assert_eq!(rota_do_link("tidal://track/<script>"), None);
        assert_eq!(
            rota_do_link(&format!("tidal://track/{}", "1".repeat(65))),
            None
        );
    }
}
