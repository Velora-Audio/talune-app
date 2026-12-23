//! A última reprodução completa ("o que estava tocando"): gravada no
//! `meta` do banco a cada troca de faixa e periodicamente (posição),
//! com tudo o que a barra precisa (título, artistas com id, álbum,
//! capa, duração, contexto) mais a posição na faixa, a fila, o modo
//! de repetição e o início da escuta. Restaurar daqui evita "Nada
//! tocando" e origem sem álbum depois de reabrir o app — sem autoplay:
//! a posição volta para a barra, o motor continua parado.

use serde::{Deserialize, Serialize};

use crate::{LibraryError, LibraryHandle, Listen};

const NOW_PLAYING_KEY: &str = "now_playing";

/// Repetição desligada no retrato (texto: "off" | "context" | "track").
fn default_repeat() -> String {
    "off".into()
}

/// O retrato completo da última reprodução: a faixa corrente da barra
/// mais onde ela parou (posição, fila, escuta). Os campos novos têm
/// `#[serde(default)]`: um retrato gravado antes deles desserializa
/// com os padrões (posição 0, fila vazia, sem carimbo de escuta).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NowPlayingInfo {
    pub track_id: String,
    pub title: String,
    /// `(id, nome)`; o id é vazio quando desconhecido.
    pub artists: Vec<(String, String)>,
    pub album_id: String,
    pub album_title: String,
    pub cover: Option<String>,
    pub duration_ms: u32,
    /// `QueueView.context_uri`; vazio = desconhecido.
    pub context: String,
    /// Posição na faixa ao gravar, em ms.
    #[serde(default)]
    pub position_ms: u32,
    /// Ids da fila na ordem de tocar (a corrente inclusive).
    #[serde(default)]
    pub queue_track_ids: Vec<String>,
    /// Índice da faixa corrente em `queue_track_ids`.
    #[serde(default)]
    pub queue_index: usize,
    /// Embaralhar ligado ao gravar.
    #[serde(default)]
    pub shuffle: bool,
    /// Modo de repetição ao gravar: "off" | "context" | "track".
    #[serde(default = "default_repeat")]
    pub repeat: String,
    /// Quando o retrato foi gravado (unix ms).
    #[serde(default)]
    pub saved_ms: i64,
    /// Início (unix ms) da escuta da faixa corrente; o restore o
    /// preserva em vez de recarimbar, para o play não contar duas
    /// vezes o tempo já ouvido antes de fechar.
    #[serde(default)]
    pub listen_started_ms: Option<i64>,
}

impl From<&Listen> for NowPlayingInfo {
    fn from(listen: &Listen) -> Self {
        Self {
            track_id: listen.track_id.clone(),
            title: listen.title.clone(),
            artists: listen.artists.clone(),
            album_id: listen.album_id.clone(),
            album_title: listen.album_title.clone(),
            cover: None,
            duration_ms: listen.duration_ms,
            context: listen.context.clone(),
            // A escuta gravada não guarda posição/fila: o retrato dela
            // nasce no começo da faixa, com o carimbo original.
            position_ms: 0,
            queue_track_ids: Vec::new(),
            queue_index: 0,
            shuffle: false,
            repeat: default_repeat(),
            saved_ms: listen.ended_ms,
            listen_started_ms: Some(listen.started_ms),
        }
    }
}

impl LibraryHandle {
    /// A faixa da barra gravada, se houver.
    pub async fn now_playing(&self) -> Result<Option<NowPlayingInfo>, LibraryError> {
        let value = self.meta(NOW_PLAYING_KEY).await?;
        Ok(value.and_then(|text| serde_json::from_str(&text).ok()))
    }

    /// Grava a faixa da barra sem esperar (entra na fila da thread do
    /// banco, na ordem das chamadas seguintes); falha vai para o log.
    pub fn set_now_playing_detached(&self, info: NowPlayingInfo) {
        self.enqueue(move |conn| {
            let text = serde_json::to_string(&info).unwrap_or_default();
            if let Err(error) = conn.execute(
                "INSERT INTO meta (key, value) VALUES (?1, ?2) \
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                [NOW_PLAYING_KEY, text.as_str()],
            ) {
                log::warn!("não foi possível gravar o now-playing na biblioteca: {error}");
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::NowPlayingInfo;
    use crate::Library;
    use crate::testing::block_on;

    #[test]
    fn now_playing_roundtrip_preserva_posicao_e_fila() {
        let dir = tempfile::tempdir().unwrap();
        let lib = Library::open(dir.path(), "42").unwrap();
        let info = NowPlayingInfo {
            track_id: "7".into(),
            title: "Song 7".into(),
            artists: vec![("10".into(), "Artist A".into())],
            album_id: "90".into(),
            album_title: "The Album".into(),
            cover: Some("https://img/7.jpg".into()),
            duration_ms: 200_000,
            context: "talune://album/90".into(),
            position_ms: 42_000,
            queue_track_ids: vec!["8".into(), "7".into(), "9".into()],
            queue_index: 1,
            shuffle: true,
            repeat: "context".into(),
            saved_ms: 1_791_763_200_000,
            listen_started_ms: Some(1_791_763_158_000),
        };
        lib.set_now_playing_detached(info.clone());
        assert_eq!(block_on(lib.now_playing()).unwrap(), Some(info));

        // Sobrevive a reabrir o banco, campo a campo.
        drop(lib);
        let lib = Library::open(dir.path(), "42").unwrap();
        let lida = block_on(lib.now_playing()).unwrap().expect("meta guardada");
        assert_eq!(lida.position_ms, 42_000);
        assert_eq!(lida.queue_track_ids, ["8", "7", "9"]);
        assert_eq!(lida.queue_index, 1);
        assert!(lida.shuffle);
        assert_eq!(lida.repeat, "context");
        assert_eq!(lida.saved_ms, 1_791_763_200_000);
        assert_eq!(lida.listen_started_ms, Some(1_791_763_158_000));
    }

    #[test]
    fn retrato_antigo_sem_campos_novos_usa_defaults() {
        // JSON gravado antes dos campos de posição/fila (só os campos
        // originais): desserializa com os padrões, sem erro.
        let antigo = r#"{"track_id":"7","title":"Song 7","artists":[["10","Artist A"]],"album_id":"90","album_title":"The Album","cover":null,"duration_ms":200000,"context":"talune://album/90"}"#;
        let info: NowPlayingInfo = serde_json::from_str(antigo).unwrap();
        assert_eq!(info.track_id, "7");
        assert_eq!(info.position_ms, 0);
        assert!(info.queue_track_ids.is_empty());
        assert_eq!(info.queue_index, 0);
        assert!(!info.shuffle);
        assert_eq!(info.repeat, "off");
        assert_eq!(info.saved_ms, 0);
        assert_eq!(info.listen_started_ms, None);
    }
}
