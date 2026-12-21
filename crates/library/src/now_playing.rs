//! A faixa da barra ("o que está tocando"): gravada a cada troca de
//! faixa no `meta` do banco, com tudo o que a barra precisa (título,
//! artistas com id, álbum, capa, duração, contexto). Restaurar daqui
//! evita "Nada tocando" e origem sem álbum depois de reabrir o app —
//! ao contrário do `last_track` do settings, que era regravado com os
//! campos vazios quando a fila remontava a faixa atual.

use serde::{Deserialize, Serialize};

use crate::{LibraryError, LibraryHandle, Listen};

const NOW_PLAYING_KEY: &str = "now_playing";

/// O retrato completo da faixa corrente da barra.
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
