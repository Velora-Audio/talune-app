//! Fonte do clipe: resolve o id de um vídeo musical na fonte de reprodução
//! (caminho local ou URL) que o `talune-clip` abre.
//!
//! O endpoint real de playback mora no núcleo (Velora Audio), fora deste
//! repo: por enquanto só há o stub de desenvolvimento abaixo.
//!
//! **Bloqueio registrado:** o endpoint real de playback de vídeo musical
//! está no núcleo (Velora Audio); quando ele existir, uma `ClipSource` de
//! verdade substitui o stub sem mexer em quem consome a trait.

use std::fmt;

/// Erro de resolução da fonte de um clipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipSourceError {
    /// Nenhuma fonte responde por este id (stub sem arquivo, catálogo fora).
    Indisponivel(String),
    /// O id pedido não existe nesta fonte.
    /// Para a fonte real do núcleo (o stub resolve todo id).
    #[allow(dead_code)]
    Desconhecido(String),
}

impl fmt::Display for ClipSourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Indisponivel(detalhe) => write!(f, "fonte do clipe indisponível: {detalhe}"),
            Self::Desconhecido(id) => write!(f, "vídeo desconhecido: {id}"),
        }
    }
}

impl std::error::Error for ClipSourceError {}

/// Resolve um id de vídeo musical na fonte de reprodução.
pub trait ClipSource {
    /// Devolve o caminho local ou a URL que o `Clip` abre.
    fn resolve(&self, video_id: &str) -> Result<String, ClipSourceError>;
}

/// Variável de dev que aponta o arquivo local do stub. A UI nunca a cita:
/// só este módulo a lê.
const ARQUIVO_DEV: &str = "TALUNE_CLIP_FILE";

/// Stub de desenvolvimento: todo id resolve para o arquivo local apontado
/// por `TALUNE_CLIP_FILE`. Só para dev — o catálogo real vem do núcleo.
pub struct StubClipSource;

impl StubClipSource {
    /// O arquivo de dev configurado, se houver (a UI usa isto para decidir
    /// se mostra o ponto de entrada, sem citar a variável).
    pub fn arquivo_dev() -> Option<String> {
        std::env::var(ARQUIVO_DEV)
            .ok()
            .filter(|valor| !valor.is_empty())
    }
}

impl ClipSource for StubClipSource {
    fn resolve(&self, _video_id: &str) -> Result<String, ClipSourceError> {
        Self::arquivo_dev().ok_or_else(|| {
            ClipSourceError::Indisponivel("sem arquivo de dev configurado".into())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stub_resolve_o_arquivo_de_dev() {
        // Sem variável: indisponível, sem pânico.
        unsafe {
            std::env::remove_var("TALUNE_CLIP_FILE");
        }
        assert!(matches!(
            StubClipSource.resolve("qualquer"),
            Err(ClipSourceError::Indisponivel(_))
        ));
        // Com variável: todo id resolve para o arquivo.
        unsafe {
            std::env::set_var("TALUNE_CLIP_FILE", "/tmp/clipe-dev.mp4");
        }
        assert_eq!(
            StubClipSource.resolve("abc123").as_deref(),
            Ok("/tmp/clipe-dev.mp4")
        );
        unsafe {
            std::env::remove_var("TALUNE_CLIP_FILE");
        }
    }
}
