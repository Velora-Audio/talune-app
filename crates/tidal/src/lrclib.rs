//! A letra da faixa tocando, do LRCLIB quando o TIDAL não tem.
//!
//! O [LRCLIB](https://lrclib.net) serve letras cruas e sincronizadas sem
//! conta nem chave. A busca tenta o `/get` exato (artista, faixa, álbum,
//! duração) e cai no `/search` ranqueado; a duração da faixa é o sinal
//! mais forte para separar versões com o mesmo nome.
//!
//! O combinado vale 30 dias em disco (`cache/lyrics`), inclusive o "não
//! achei" (cache negativo). Erro transitório (429/5xx, timeout) nunca
//! cacheia e repete após 2 s e 5 s.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use talune_model as model;

use crate::error::ApiError;

/// A base do LRCLIB.
pub(crate) const LRCLIB_API: &str = "https://lrclib.net/api";
/// A letra não muda; um combinado cacheado vale por este tempo.
const CACHE_LIFETIME: Duration = Duration::from_secs(30 * 24 * 60 * 60);
/// Um candidato além desta distância da faixa tocando é outra
/// gravação, por melhor que o nome case.
const MAX_DRIFT_SECS: f64 = 30.0;

/// Quanto esperar antes de cada retentativa automática de um erro
/// transitório.
const RETRY_DELAYS: [Duration; 2] = [Duration::from_secs(2), Duration::from_secs(5)];
/// Um `Retry-After` além disto não é honrado.
const RETRY_AFTER_MAX: Duration = Duration::from_secs(10);

/// O que identifica a faixa na busca de letras.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LyricsQuery {
    pub artist: String,
    pub title: String,
    pub album: String,
    pub duration_ms: u32,
}

/// Busca a letra para `query`, valendo-se do cache em disco quando
/// ele ainda está fresco.
pub async fn fetch(
    http: &reqwest::Client,
    api: &str,
    cache_dir: &Path,
    query: &LyricsQuery,
) -> Result<Option<model::Lyrics>, ApiError> {
    fetch_with_delays(http, api, cache_dir, query, &RETRY_DELAYS).await
}

/// O [`fetch`] contra `delays`: a costura dos testes usa pausas curtas.
async fn fetch_with_delays(
    http: &reqwest::Client,
    api: &str,
    cache_dir: &Path,
    query: &LyricsQuery,
    delays: &[Duration],
) -> Result<Option<model::Lyrics>, ApiError> {
    let cache_path = cache_dir.join(format!("{}.json", cache_key(query)));
    if let Some(cached) = read_cached(&cache_path) {
        return Ok(cached);
    }
    let mut delays = delays.iter();
    let found = loop {
        match lookup(http, api, query).await {
            Ok(found) => break found,
            Err(Attempt::Fatal(error)) => return Err(error),
            Err(transient @ (Attempt::Busy { .. } | Attempt::Down(_))) => {
                log::info!("letras: {transient}");
                let error = transient.into_api_error();
                let Some(&delay) = delays.next() else {
                    return Err(error);
                };
                let wait = match &error {
                    ApiError::RateLimited(Some(after)) if *after <= RETRY_AFTER_MAX => *after,
                    _ => delay,
                };
                tokio::time::sleep(wait).await;
            }
        }
    };
    write_cached(&cache_path, &found);
    Ok(found)
}

/// O erro de uma tentativa: definitivo ou transitório (LRCLIB ocupado
/// — 429, 500, 502, 503, 504 — ou inalcançável — timeout, conexão).
#[derive(Debug)]
enum Attempt {
    Fatal(ApiError),
    Busy { retry_after: Option<Duration> },
    Down(String),
}

impl Attempt {
    /// O erro a expor quando os transitórios esgotam as retentativas.
    fn into_api_error(self) -> ApiError {
        match self {
            Self::Fatal(error) => error,
            Self::Busy { retry_after } => ApiError::RateLimited(retry_after),
            Self::Down(detail) => ApiError::Network(detail),
        }
    }
}

impl std::fmt::Display for Attempt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Fatal(error) => write!(f, "{error}"),
            Self::Busy { .. } => write!(f, "LRCLIB ocupado"),
            Self::Down(_) => write!(f, "LRCLIB inalcançável"),
        }
    }
}

async fn lookup(
    http: &reqwest::Client,
    api: &str,
    query: &LyricsQuery,
) -> Result<Option<model::Lyrics>, Attempt> {
    let title = clean_title(&query.title);
    let artist = clean_artist(&query.artist);
    if title.is_empty() || artist.is_empty() {
        return Ok(None);
    }
    let duration = (query.duration_ms / 1000).to_string();
    let mut exact = vec![
        ("artist_name", artist.as_str()),
        ("track_name", title.as_str()),
    ];
    if !query.album.trim().is_empty() {
        exact.push(("album_name", query.album.trim()));
    }
    if query.duration_ms > 0 {
        exact.push(("duration", duration.as_str()));
    }
    if let Some(record) = get::<Record>(http, api, "/get", &exact).await?
        && let Some(lyrics) = record.lyrics()
    {
        return Ok(Some(lyrics));
    }
    let candidates = get::<Vec<Record>>(
        http,
        api,
        "/search",
        &[
            ("artist_name", artist.as_str()),
            ("track_name", title.as_str()),
        ],
    )
    .await?
    .unwrap_or_default();
    Ok(pick(candidates, query).and_then(|record| record.lyrics()))
}

/// Uma requisição ao LRCLIB. 404 é "ninguém transcreveu" e 400 é
/// "não é uma pergunta que eu responda"; nenhum dos dois é falha.
async fn get<T: DeserializeOwned>(
    http: &reqwest::Client,
    api: &str,
    path: &str,
    params: &[(&str, &str)],
) -> Result<Option<T>, Attempt> {
    let response = match http
        .get(format!("{api}{path}"))
        .query(params)
        .header("Accept", "application/json")
        .send()
        .await
    {
        Ok(response) => response,
        Err(error) if error.is_timeout() || error.is_connect() => {
            return Err(Attempt::Down(format!("LRCLIB inalcançável: {error}")));
        }
        Err(error) => {
            return Err(Attempt::Fatal(ApiError::Network(format!(
                "LRCLIB: {error}"
            ))));
        }
    };
    let status = response.status();
    if matches!(status.as_u16(), 429 | 500 | 502 | 503 | 504) {
        let retry_after = response
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.trim().parse::<u64>().ok())
            .map(Duration::from_secs);
        return Err(Attempt::Busy { retry_after });
    }
    if status == reqwest::StatusCode::NOT_FOUND || status == reqwest::StatusCode::BAD_REQUEST {
        return Ok(None);
    }
    if !status.is_success() {
        return Err(Attempt::Fatal(ApiError::Status {
            status: status.as_u16(),
            sub_status: None,
            message: format!("LRCLIB respondeu {status}"),
        }));
    }
    response
        .json()
        .await
        .map_err(|error| {
            Attempt::Fatal(ApiError::Decode(format!(
                "resposta ilegível do LRCLIB: {error}"
            )))
        })
        .map(Some)
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Record {
    track_name: String,
    artist_name: String,
    duration: Option<f64>,
    instrumental: bool,
    synced_lyrics: Option<String>,
    plain_lyrics: Option<String>,
}

impl Record {
    fn synced(&self) -> Option<&str> {
        self.synced_lyrics
            .as_deref()
            .filter(|text| !text.trim().is_empty())
    }

    fn plain(&self) -> Option<&str> {
        self.plain_lyrics
            .as_deref()
            .filter(|text| !text.trim().is_empty())
    }

    /// A letra do registro. A sincronizada mantém as linhas vazias
    /// carimbadas — a pausa que a UI rende como ♪.
    fn lyrics(&self) -> Option<model::Lyrics> {
        if self.instrumental {
            return Some(model::Lyrics {
                instrumental: true,
                ..model::Lyrics::default()
            });
        }
        if let Some(synced) = self.synced() {
            let lines = crate::lyrics::parse_lrc(synced);
            if !lines.is_empty() {
                return Some(model::Lyrics {
                    lines,
                    synced: true,
                    instrumental: false,
                    provider: None,
                    rtl: false,
                });
            }
        }
        let plain = self.plain()?;
        Some(model::Lyrics {
            lines: plain
                .lines()
                .map(|line| model::LyricsLine {
                    at_ms: None,
                    text: line.trim_end().to_string(),
                })
                .collect(),
            synced: false,
            instrumental: false,
            provider: None,
            rtl: false,
        })
    }
}

/// O quanto um resultado combina com o que toca; `None` elimina.
fn score(record: &Record, query: &LyricsQuery) -> Option<i64> {
    if !loose_match(&record.track_name, &clean_title(&query.title)) {
        return None;
    }
    let mut score = 0;
    if loose_match(&record.artist_name, &clean_artist(&query.artist)) {
        score += 1000;
    }
    if query.duration_ms > 0
        && let Some(duration) = record.duration.filter(|duration| *duration > 0.0)
    {
        let drift = (duration - f64::from(query.duration_ms) / 1000.0).abs();
        if drift > MAX_DRIFT_SECS {
            return None;
        }
        score += ((MAX_DRIFT_SECS - drift) * 10.0) as i64;
    }
    // A sincronia é o ponto, então ela desempatada.
    if record.synced().is_some() {
        score += 200;
    } else if record.plain().is_some() {
        score += 50;
    }
    Some(score)
}

fn pick(records: Vec<Record>, query: &LyricsQuery) -> Option<Record> {
    let mut best: Option<(i64, Record)> = None;
    for record in records {
        let Some(score) = score(&record, query) else {
            continue;
        };
        if best.as_ref().is_none_or(|(held, _)| score > *held) {
            best = Some((score, record));
        }
    }
    best.map(|(_, record)| record)
}

// ---- nomes ---------------------------------------------------------------

/// Palavras que o título carrega entre colchetes e o banco não tem.
const BRACKET_NOISE: &[&str] = &[
    "remaster",
    "remastered",
    "remix",
    "live",
    "acoustic",
    "version",
    "edit",
    "mix",
    "mono",
    "stereo",
    "deluxe",
    "bonus",
    "expanded",
    "explicit",
    "anniversary",
    "feat",
    "featuring",
    "with",
];

/// O que um sufixo " - " diz quando não é parte do título.
const SUFFIX_NOISE: &[&str] = &[
    "remaster",
    "remastered",
    "radio edit",
    "single version",
    "album version",
    "live",
    "mono",
    "stereo",
    "rerecorded",
    "re-recorded",
];

/// Invisíveis sem sentido: zero-width space, word joiner, operadores
/// invisíveis e BOM. Não o joiner nem o non-joiner, que seguram
/// sequências de emoji e palavras do persa e do híndi.
fn is_disposable(c: char) -> bool {
    matches!(c, '\u{200b}' | '\u{2060}'..='\u{2064}' | '\u{feff}')
}

/// Se `text` contém `phrase` como palavras inteiras, sem caso.
fn has_phrase(text: &str, phrase: &str) -> bool {
    let words: Vec<String> = text
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric() && c != '-')
        .filter(|word| !word.is_empty())
        .map(|word| word.trim_matches('-').to_string())
        .collect();
    let wanted: Vec<&str> = phrase.split(' ').collect();
    words
        .windows(wanted.len())
        .any(|window| window.iter().zip(&wanted).all(|(a, b)| a == b))
}

/// Tira o que o player põe no título e o banco deixa fora:
/// "(Remastered 2011)", " - Live at Wembley", "feat. Someone".
pub fn clean_title(title: &str) -> String {
    let original: String = title.chars().filter(|c| !is_disposable(*c)).collect();
    let mut cleaned = String::with_capacity(original.len());
    let mut rest = original.as_str();
    while let Some(open) = rest.find(['(', '[']) {
        let closer = if rest[open..].starts_with('(') {
            ')'
        } else {
            ']'
        };
        let Some(close) = rest[open..].find(closer) else {
            break;
        };
        let inner = &rest[open + 1..open + close];
        let noisy = BRACKET_NOISE.iter().any(|word| has_phrase(inner, word));
        if noisy {
            cleaned.push_str(rest[..open].trim_end());
        } else {
            cleaned.push_str(&rest[..open + close + 1]);
        }
        rest = &rest[open + close + 1..];
    }
    cleaned.push_str(rest);
    let mut cleaned = cleaned.trim().to_string();
    // " - Remastered 2009" e amigos, do primeiro traço cuja cauda é
    // ruído; um traço dentro de um título real fica.
    let mut cut = None;
    for (index, _) in cleaned.match_indices(" - ") {
        let tail = &cleaned[index + 3..];
        if SUFFIX_NOISE.iter().any(|phrase| has_phrase(tail, phrase))
            || tail
                .split_whitespace()
                .next()
                .is_some_and(|word| word.len() == 4 && word.chars().all(|c| c.is_ascii_digit()))
                && has_phrase(tail, "version")
        {
            cut = Some(index);
            break;
        }
    }
    if let Some(index) = cut {
        cleaned.truncate(index);
    }
    let cleaned = strip_featuring(cleaned.trim());
    if cleaned.is_empty() {
        original.trim().to_string()
    } else {
        cleaned
    }
}

/// Tudo de um "feat", "ft" ou "featuring" solitário em diante.
fn strip_featuring(text: &str) -> String {
    // O marcador é procurado numa cópia em minúsculas e o corte é feito
    // no `text`; minúscula nem sempre tem o mesmo tamanho (o 'İ' turco
    // ganha um byte, o sharp s maiúsculo perde um). `starts` leva cada
    // posição da cópia de volta ao mesmo lugar no `text`, então nenhuma
    // posição é usada na string em que não foi medida.
    let mut lower = String::with_capacity(text.len());
    let mut starts: Vec<usize> = Vec::with_capacity(text.len() + 1);
    for (at, character) in text.char_indices() {
        for lowered in character.to_lowercase() {
            for _ in 0..lowered.len_utf8() {
                starts.push(at);
            }
            lower.push(lowered);
        }
    }
    starts.push(text.len());
    let mut cut = None;
    for marker in ["featuring", "feat", "ft"] {
        let mut from = 0;
        while let Some(found) = lower[from..].find(marker) {
            let start = from + found;
            let end = start + marker.len();
            let before = lower[..start].trim_end_matches(['-', '(']).trim_end();
            let preceded = before.len() < start && !before.is_empty();
            let followed = lower[end..]
                .strip_prefix('.')
                .unwrap_or(&lower[end..])
                .starts_with(' ');
            if preceded && followed {
                let at = before.len();
                cut = Some(cut.map_or(at, |held: usize| held.min(at)));
                break;
            }
            from = end;
        }
    }
    match cut {
        Some(at) => text[..starts[at]].trim().to_string(),
        None => text.trim().to_string(),
    }
}

/// O player colabora de um jeito que o banco não arquiva, e o LRCLIB
/// às vezes guarda "TOOL;Tool" para um artista só.
pub fn clean_artist(artist: &str) -> String {
    let original: String = artist.chars().filter(|c| !is_disposable(*c)).collect();
    let cleaned = strip_featuring(&original);
    let cleaned = cleaned.split(';').next().unwrap_or_default().trim();
    if cleaned.is_empty() {
        original.trim().to_string()
    } else {
        cleaned.to_string()
    }
}

/// Minúsculas, acentos dobrados, sem pontuação, um espaço entre palavras.
fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for c in text.chars() {
        let folded = fold(c);
        if folded == '\'' || folded == '’' || folded == '`' {
            continue;
        }
        if folded == '&' {
            for word in [' ', 'a', 'n', 'd', ' '] {
                push_normalized(&mut out, &mut space, word);
            }
            continue;
        }
        push_normalized(&mut out, &mut space, folded);
    }
    out.trim().to_string()
}

fn push_normalized(out: &mut String, space: &mut bool, c: char) {
    if c.is_alphanumeric() {
        out.extend(c.to_lowercase());
        *space = false;
    } else if !*space {
        out.push(' ');
        *space = true;
    }
}

/// A letra crua por trás dos acentos latinos que o título carrega.
fn fold(c: char) -> char {
    match c {
        'À'..='Å' | 'à'..='å' => 'a',
        'Ç' | 'ç' => 'c',
        'È'..='Ë' | 'è'..='ë' => 'e',
        'Ì'..='Ï' | 'ì'..='ï' => 'i',
        'Ñ' | 'ñ' => 'n',
        'Ò'..='Ö' | 'Ø' | 'ò'..='ö' | 'ø' => 'o',
        'Ù'..='Ü' | 'ù'..='ü' => 'u',
        'Ý' | 'ý' | 'ÿ' => 'y',
        'ß' => 's',
        _ => c,
    }
}

fn loose_match(left: &str, right: &str) -> bool {
    let a = normalize(left);
    let b = normalize(right);
    if a.is_empty() || b.is_empty() {
        return false;
    }
    a == b || a.contains(&b) || b.contains(&a)
}

// ---- cache -----------------------------------------------------------------

#[derive(Serialize, Deserialize)]
struct Cached {
    found: Option<model::Lyrics>,
}

fn cache_key(query: &LyricsQuery) -> String {
    let digest = Sha1::digest(
        format!(
            "{}|{}|{}|{}",
            query.artist, query.title, query.album, query.duration_ms
        )
        .as_bytes(),
    );
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// O combinado guardado em `path`, enquanto fresco (`None` incluso).
pub(crate) fn read_cached(path: &Path) -> Option<Option<model::Lyrics>> {
    read_cache(&path.to_path_buf())
}

/// Guarda o combinado em `path`, `None` incluso.
pub(crate) fn write_cached(path: &Path, found: &Option<model::Lyrics>) {
    write_cache(path, found);
}

fn read_cache(path: &PathBuf) -> Option<Option<model::Lyrics>> {
    let modified = std::fs::metadata(path).ok()?.modified().ok()?;
    if modified.elapsed().unwrap_or(CACHE_LIFETIME) >= CACHE_LIFETIME {
        return None;
    }
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<Cached>(&text)
        .ok()
        .map(|cached| cached.found)
}

fn write_cache(path: &Path, found: &Option<model::Lyrics>) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string(&Cached {
        found: found.clone(),
    }) {
        let _ = std::fs::write(path, text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::{HttpConfig, ProxyConfig, build_client};
    use crate::test_server::{ScriptedResponse, TestServer};

    fn consulta() -> LyricsQuery {
        LyricsQuery {
            artist: "Artist".into(),
            title: "Song".into(),
            album: String::new(),
            duration_ms: 200_000,
        }
    }

    fn registro(faixa: &str, artista: &str, duracao: f64, sincronizada: bool) -> Record {
        Record {
            track_name: faixa.into(),
            artist_name: artista.into(),
            duration: Some(duracao),
            instrumental: false,
            synced_lyrics: sincronizada.then(|| "[00:01.00] a".to_string()),
            plain_lyrics: Some("a".to_string()),
        }
    }

    fn cliente() -> reqwest::Client {
        build_client(&HttpConfig {
            proxy: ProxyConfig::Off,
            user_agent: "TaluneGPUI-test/0.1".into(),
        })
        .expect("client")
    }

    #[test]
    fn titles_lose_what_a_database_leaves_out() {
        assert_eq!(clean_title("Song (Remastered 2011)"), "Song");
        assert_eq!(clean_title("Song - Live at Wembley"), "Song");
        assert_eq!(clean_title("Song - 2009 Remaster"), "Song");
        assert_eq!(clean_title("Song (feat. Someone)"), "Song");
        assert_eq!(clean_title("Song feat. Someone"), "Song");
        assert_eq!(clean_title("Song ft. Someone"), "Song");
        assert_eq!(clean_title("Song (Part One)"), "Song (Part One)");
        assert_eq!(clean_title("Hyphen - Ated"), "Hyphen - Ated");
        assert_eq!(clean_title("(Remastered)"), "(Remastered)", "nunca vazio");
        assert_eq!(clean_title("Feat\u{200b}ure"), "Feature");
        assert_eq!(clean_artist("TOOL;Tool"), "TOOL");
        assert_eq!(clean_artist("Artist feat. Guest"), "Artist");
        assert_eq!(clean_artist("Artist (feat. Guest)"), "Artist");
        assert_eq!(clean_artist("Beyoncé"), "Beyoncé");
    }

    #[test]
    fn matching_is_loose_about_case_accents_and_punctuation() {
        assert!(loose_match("Beyoncé", "beyonce"));
        assert!(loose_match("Rock & Roll", "rock and roll"));
        assert!(loose_match("Don't Stop", "dont stop"));
        assert!(loose_match("Song (Live)", "Song"));
        assert!(!loose_match("Something", "Else"));
        assert!(!loose_match("", "Else"));
    }

    #[test]
    fn score_rejects_drift_over_30s() {
        let query = consulta();
        // O mais perto do comprimento leva; a sincronizada desempatada.
        let escolhido = pick(
            vec![
                registro("Song", "Artist", 260.0, true),
                registro("Song", "Artist", 201.0, false),
                registro("Song", "Artist", 202.0, true),
                registro("Other", "Artist", 200.0, true),
            ],
            &query,
        )
        .unwrap();
        assert_eq!(escolhido.duration, Some(202.0));
        // Além de 30 s de deriva, nem o nome igual salva.
        assert!(pick(vec![registro("Song", "Artist", 400.0, true)], &query).is_none());
        assert!(score(&registro("Song", "Artist", 230.01, true), &query).is_none());
        assert!(score(&registro("Song", "Artist", 230.0, true), &query).is_some());
    }

    #[tokio::test]
    async fn fetch_uses_cache() {
        let server = TestServer::start().await;
        let corpo = serde_json::json!({
            "trackName": "Song",
            "artistName": "Artist",
            "duration": 200.0,
            "syncedLyrics": "[00:01.00] a",
            "plainLyrics": "a",
        });
        // Uma resposta avulsa se repete; o par consome o 200 e fixa o 404.
        server.on(
            "GET",
            "/get",
            ScriptedResponse::json(200, &corpo.to_string()),
        );
        server.on(
            "GET",
            "/get",
            ScriptedResponse::json(404, r#"{"message":"não achei"}"#),
        );
        server.on("GET", "/search", ScriptedResponse::json(200, "[]"));
        let http = cliente();
        let dir = tempfile::tempdir().expect("tempdir");
        let api = server.base_url();
        let query = consulta();

        let letra = fetch_with_delays(&http, &api, dir.path(), &query, &[])
            .await
            .expect("letras")
            .expect("o /get tem uma");
        assert!(letra.synced);
        assert_eq!(letra.lines.len(), 1);
        let pedidos = server.requests().len();
        assert_eq!(pedidos, 1);

        // A segunda chamada sai do disco: nenhum GET novo.
        let de_novo = fetch_with_delays(&http, &api, dir.path(), &query, &[])
            .await
            .expect("letras")
            .expect("o cache tem uma");
        assert_eq!(de_novo, letra);
        assert_eq!(server.requests().len(), pedidos);

        // O "não achei" também cacheia: 404 + busca vazia, uma vez só.
        let ausente = LyricsQuery {
            title: "Missing".into(),
            ..consulta()
        };
        let nada = fetch_with_delays(&http, &api, dir.path(), &ausente, &[])
            .await
            .expect("ausência não é erro");
        assert_eq!(nada, None);
        let pedidos = server.requests().len();
        let nada_de_novo = fetch_with_delays(&http, &api, dir.path(), &ausente, &[])
            .await
            .expect("ausência não é erro");
        assert_eq!(nada_de_novo, None);
        assert_eq!(server.requests().len(), pedidos, "o negativo sai do disco");
    }

    #[tokio::test]
    async fn fetch_never_caches_busy() {
        let server = TestServer::start().await;
        server.on(
            "GET",
            "/get",
            ScriptedResponse::json(503, r#"{"message":"ocupado"}"#),
        );
        let http = cliente();
        let dir = tempfile::tempdir().expect("tempdir");
        let api = server.base_url();

        // Esgotadas as retentativas, o 503 vira erro — e nada é guardado.
        let erro = fetch_with_delays(
            &http,
            &api,
            dir.path(),
            &consulta(),
            &[Duration::from_millis(1)],
        )
        .await
        .expect_err("ocupado não é letra");
        assert!(matches!(erro, ApiError::RateLimited(_)), "{erro:?}");
        let guardados: Vec<_> = std::fs::read_dir(dir.path()).expect("cache dir").collect();
        assert!(guardados.is_empty(), "transitório nunca cacheia");
    }
}
