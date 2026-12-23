//! O índice das capas em disco (fixas `still` + mp4 `video`, P22D no
//! mesmo índice): uma linha por URL canônica, com o caminho do arquivo,
//! o tamanho e os carimbos de acesso/criação. A evicção é por espécie e
//! por acesso ([`evictar_conn`]: apaga as linhas mais velhas por
//! `accessed_ms` até caber no teto e devolve os caminhos — o SQL apaga
//! as linhas, o app apaga os arquivos). A última linha da espécie nunca
//! cai: índice vazio obriga baixar tudo de novo sem economizar um byte.
//!
//! Disciplina da `settings`/`downloads` vizinhas: escrita pela thread do
//! banco via [`crate::LibraryHandle`], leitura de arquivo verificada por
//! quem chama (linha sem arquivo é miss + limpeza, nunca pânico).

use rusqlite::Connection;
use sha1::{Digest, Sha1};

use crate::{LibraryError, LibraryHandle};

/// A espécie fixa (jpg 1280 canônico) no índice.
pub const COVER_KIND_STILL: &str = "still";

/// A espécie animada (mp4) no índice.
pub const COVER_KIND_VIDEO: &str = "video";

/// Uma linha do índice: tudo próprio (`Send`, para a thread do banco).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverEntry {
    /// A chave da URL canônica (1280 única, ver [`url_hash`]).
    pub url_hash: String,
    /// [`COVER_KIND_STILL`] ou [`COVER_KIND_VIDEO`].
    pub kind: String,
    /// O tamanho servido em pixels (1280 nas fixas canônicas).
    pub size_px: u32,
    /// O caminho do arquivo no cache do app.
    pub path: String,
    /// Os bytes ocupados.
    pub bytes: u64,
    /// O tipo do conteúdo (`image/jpeg`, `video/mp4`).
    pub content_type: String,
    /// O último acesso em ms desde a época (manda na evicção).
    pub accessed_ms: i64,
    /// A criação em ms desde a época (não muda no upsert).
    pub created_ms: i64,
}

/// A chave da URL no índice: `sha1` da URL canônica em hex (como o
/// radical dos arquivos da loja de downloads — opaco e estável).
pub fn url_hash(url: &str) -> String {
    let mut h = Sha1::new();
    h.update(url.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// O agora em ms desde a época (o carimbo de acesso/criação).
pub fn agora_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis().min(i64::MAX as u128) as i64)
        .unwrap_or(0)
}

/// Grava a linha (upsert pela URL: o acesso acompanha o novo, a criação
/// mantém a original).
fn registrar_conn(c: &Connection, e: &CoverEntry) -> rusqlite::Result<()> {
    c.execute(
        "INSERT INTO cover_cache
            (url_hash, kind, size_px, path, bytes, content_type, accessed_ms, created_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(url_hash) DO UPDATE SET
            kind = excluded.kind,
            size_px = excluded.size_px,
            path = excluded.path,
            bytes = excluded.bytes,
            content_type = excluded.content_type,
            accessed_ms = excluded.accessed_ms",
        rusqlite::params![
            e.url_hash,
            e.kind,
            e.size_px as i64,
            e.path,
            e.bytes.min(i64::MAX as u64) as i64,
            e.content_type,
            e.accessed_ms,
            e.created_ms,
        ],
    )
    .map(|_| ())
}

/// A linha da `url_hash` (`None` sem linha).
fn buscar_conn(c: &Connection, url_hash: &str) -> rusqlite::Result<Option<CoverEntry>> {
    use rusqlite::OptionalExtension;
    c.query_row(
        "SELECT url_hash, kind, size_px, path, bytes, content_type, accessed_ms, created_ms
         FROM cover_cache WHERE url_hash = ?1",
        [url_hash],
        |r| {
            Ok(CoverEntry {
                url_hash: r.get(0)?,
                kind: r.get(1)?,
                size_px: r.get::<_, i64>(2)?.max(0) as u32,
                path: r.get(3)?,
                bytes: r.get::<_, i64>(4)?.max(0) as u64,
                content_type: r.get(5)?,
                accessed_ms: r.get(6)?,
                created_ms: r.get(7)?,
            })
        },
    )
    .optional()
}

/// Encosta no acesso (o acerto do LRU).
fn tocar_conn(c: &Connection, url_hash: &str, accessed_ms: i64) -> rusqlite::Result<()> {
    c.execute(
        "UPDATE cover_cache SET accessed_ms = ?2 WHERE url_hash = ?1",
        rusqlite::params![url_hash, accessed_ms],
    )
    .map(|_| ())
}

/// Os bytes ocupados pela espécie (sem linhas: 0).
fn bytes_conn(c: &Connection, kind: &str) -> rusqlite::Result<u64> {
    c.query_row(
        "SELECT COALESCE(SUM(bytes), 0) FROM cover_cache WHERE kind = ?1",
        [kind],
        |r| r.get::<_, i64>(0),
    )
    .map(|v| v.max(0) as u64)
}

/// Expulsa as mais velhas da espécie (por `accessed_ms`) até caber em
/// `teto_bytes` e devolve os caminhos para o app apagar. A última linha
/// da espécie nunca cai.
fn evictar_conn(c: &Connection, kind: &str, teto_bytes: u64) -> rusqlite::Result<Vec<String>> {
    let mut saidos = Vec::new();
    let mut total = bytes_conn(c, kind)?;
    while total > teto_bytes {
        let restantes: i64 = c.query_row(
            "SELECT COUNT(*) FROM cover_cache WHERE kind = ?1",
            [kind],
            |r| r.get(0),
        )?;
        if restantes <= 1 {
            break;
        }
        use rusqlite::OptionalExtension;
        let mais_velha: Option<(String, String, i64)> = c
            .query_row(
                "SELECT url_hash, path, bytes FROM cover_cache
                 WHERE kind = ?1 ORDER BY accessed_ms ASC, url_hash ASC LIMIT 1",
                [kind],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        let Some((hash, path, bytes)) = mais_velha else {
            break;
        };
        c.execute("DELETE FROM cover_cache WHERE url_hash = ?1", [hash])?;
        total = total.saturating_sub(bytes.max(0) as u64);
        saidos.push(path);
    }
    Ok(saidos)
}

impl LibraryHandle {
    /// Grava a linha do índice (upsert pela URL).
    pub async fn cover_registrar(&self, entry: CoverEntry) -> Result<(), LibraryError> {
        self.call(move |c| registrar_conn(c, &entry)).await
    }

    /// A linha da `url_hash` (`None` sem linha). Quem chama verifica o
    /// arquivo: linha sem arquivo é miss (limpa com `cover_remover`).
    pub async fn cover_buscar(&self, url_hash: &str) -> Result<Option<CoverEntry>, LibraryError> {
        let url_hash = url_hash.to_owned();
        self.call(move |c| buscar_conn(c, &url_hash)).await
    }

    /// Encosta no acesso (o acerto do LRU).
    pub async fn cover_tocar(&self, url_hash: &str, accessed_ms: i64) -> Result<(), LibraryError> {
        let url_hash = url_hash.to_owned();
        self.call(move |c| tocar_conn(c, &url_hash, accessed_ms))
            .await
    }

    /// Apaga a linha da `url_hash` (a limpeza da linha sem arquivo).
    pub async fn cover_remover(&self, url_hash: &str) -> Result<(), LibraryError> {
        let url_hash = url_hash.to_owned();
        self.call(move |c| {
            c.execute("DELETE FROM cover_cache WHERE url_hash = ?1", [url_hash])?;
            Ok(())
        })
        .await
    }

    /// Expulsa as mais velhas da espécie até caber em `teto_bytes` e
    /// devolve os caminhos para o app apagar do disco.
    pub async fn cover_evictar(
        &self,
        kind: &str,
        teto_bytes: u64,
    ) -> Result<Vec<String>, LibraryError> {
        let kind = kind.to_owned();
        self.call(move |c| evictar_conn(c, &kind, teto_bytes)).await
    }

    /// Os bytes ocupados pela espécie no índice.
    pub async fn cover_bytes(&self, kind: &str) -> Result<u64, LibraryError> {
        let kind = kind.to_owned();
        self.call(move |c| bytes_conn(c, &kind)).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Library;
    use crate::testing::block_on;

    /// Uma linha de teste: mp4 para vídeo, jpg para fixa.
    fn entrada(hash: &str, kind: &str, bytes: u64, acesso_ms: i64) -> CoverEntry {
        let (ext, tipo) = if kind == COVER_KIND_VIDEO {
            ("mp4", "video/mp4")
        } else {
            ("jpg", "image/jpeg")
        };
        CoverEntry {
            url_hash: hash.into(),
            kind: kind.into(),
            size_px: 1280,
            path: format!("/c/{hash}.{ext}"),
            bytes,
            content_type: tipo.into(),
            accessed_ms: acesso_ms,
            created_ms: acesso_ms,
        }
    }

    #[test]
    fn url_hash_e_estavel_e_opaca() {
        let a = url_hash("https://resources.tidal.com/images/a1b2/c3d4/1280x1280.jpg");
        let b = url_hash("https://resources.tidal.com/images/a1b2/c3d4/1280x1280.jpg");
        assert_eq!(a, b);
        assert_eq!(a.len(), 40);
        assert!(a.bytes().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, url_hash("https://x/outra.jpg"));
    }

    #[test]
    fn cover_cache_index_survives_reopen_and_evicts_oldest() {
        let dir = tempfile::tempdir().unwrap();
        let first = Library::open(dir.path(), "42").unwrap();
        for (hash, acesso) in [("h1", 100), ("h2", 200), ("h3", 300)] {
            block_on(first.cover_registrar(entrada(hash, COVER_KIND_VIDEO, 10, acesso))).unwrap();
        }
        assert_eq!(block_on(first.cover_bytes(COVER_KIND_VIDEO)).unwrap(), 30);
        drop(first);

        // O índice sobrevive a reabrir o banco.
        let second = Library::open(dir.path(), "42").unwrap();
        assert!(
            block_on(second.cover_buscar("h1")).unwrap().is_some(),
            "a linha atravessa a reabertura"
        );
        // 30 bytes em 3 linhas, teto para 20: a mais velha (h1) cai.
        let vitimas = block_on(second.cover_evictar(COVER_KIND_VIDEO, 20)).unwrap();
        assert_eq!(vitimas, vec!["/c/h1.mp4".to_string()]);
        assert!(block_on(second.cover_buscar("h1")).unwrap().is_none());
        assert!(block_on(second.cover_buscar("h2")).unwrap().is_some());
        assert!(block_on(second.cover_buscar("h3")).unwrap().is_some());
        assert_eq!(block_on(second.cover_bytes(COVER_KIND_VIDEO)).unwrap(), 20);
    }

    #[test]
    fn eviccao_mp4_respeita_orcamento_video_sem_tocar_fixas() {
        let dir = tempfile::tempdir().unwrap();
        let lib = Library::open(dir.path(), "42").unwrap();
        // Orçamento único de 90: 1/3 das fixas (30), 2/3 do vídeo (60).
        block_on(lib.cover_registrar(entrada("s1", COVER_KIND_STILL, 30, 50))).unwrap();
        for (hash, acesso) in [("v1", 100), ("v2", 200), ("v3", 300)] {
            block_on(lib.cover_registrar(entrada(hash, COVER_KIND_VIDEO, 30, acesso))).unwrap();
        }
        // O vídeo passa do seu teto (90 > 60): só o mp4 mais velho sai.
        let vitimas = block_on(lib.cover_evictar(COVER_KIND_VIDEO, 60)).unwrap();
        assert_eq!(vitimas, vec!["/c/v1.mp4".to_string()]);
        // As fixas seguem intactas, assim como os mp4 mais novos.
        assert!(block_on(lib.cover_buscar("s1")).unwrap().is_some());
        assert_eq!(block_on(lib.cover_bytes(COVER_KIND_STILL)).unwrap(), 30);
        assert!(block_on(lib.cover_buscar("v1")).unwrap().is_none());
        assert!(block_on(lib.cover_buscar("v2")).unwrap().is_some());
        assert!(block_on(lib.cover_buscar("v3")).unwrap().is_some());
        assert_eq!(block_on(lib.cover_bytes(COVER_KIND_VIDEO)).unwrap(), 60);
    }
}
