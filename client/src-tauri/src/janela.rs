use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

const ARQUIVO: &str = "janela.json";

#[derive(Deserialize, Serialize)]
struct PreferenciaJanela {
    fechar_oculta: bool,
}

pub fn ler_de(caminho: &Path) -> bool {
    let Ok(bytes) = std::fs::read(caminho) else {
        return false;
    };
    serde_json::from_slice::<PreferenciaJanela>(&bytes)
        .map(|preferencia| preferencia.fechar_oculta)
        .unwrap_or(false)
}

pub fn gravar_em(caminho: &Path, fechar_oculta: bool) {
    if let Some(pasta) = caminho.parent() {
        let _ = std::fs::create_dir_all(pasta);
    }
    let Ok(bytes) = serde_json::to_vec(&PreferenciaJanela { fechar_oculta }) else {
        return;
    };
    let _ = std::fs::write(caminho, bytes);
}

fn caminho(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .map(|pasta| pasta.join(ARQUIVO))
        .ok()
}

pub fn ler(app: &AppHandle) -> bool {
    caminho(app)
        .map(|caminho| ler_de(&caminho))
        .unwrap_or(false)
}

pub fn gravar(app: &AppHandle, fechar_oculta: bool) {
    if let Some(caminho) = caminho(app) {
        gravar_em(&caminho, fechar_oculta);
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::{gravar_em, ler_de};

    static SEQUENCIA: AtomicU32 = AtomicU32::new(0);

    fn caminho_temporario() -> PathBuf {
        let sequencia = SEQUENCIA.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "talune-janela-{}-{sequencia}.json",
            std::process::id()
        ))
    }

    #[test]
    fn arquivo_ausente_desliga_fechar_oculta() {
        let caminho = caminho_temporario();
        let _ = std::fs::remove_file(&caminho);

        assert!(!ler_de(&caminho));
    }

    #[test]
    fn arquivo_corrompido_desliga_fechar_oculta() {
        let caminho = caminho_temporario();
        std::fs::write(&caminho, b"{ nao e json").expect("grava lixo");

        assert!(!ler_de(&caminho));

        let _ = std::fs::remove_file(&caminho);
    }

    #[test]
    fn gravar_e_ler_devolvem_o_valor_gravado() {
        let caminho = caminho_temporario();

        gravar_em(&caminho, true);
        assert!(ler_de(&caminho));

        gravar_em(&caminho, false);
        assert!(!ler_de(&caminho));

        let _ = std::fs::remove_file(&caminho);
    }

    #[test]
    fn gravar_cria_a_pasta_do_arquivo() {
        let pasta = caminho_temporario().with_extension("");
        let caminho = pasta.join("janela.json");

        gravar_em(&caminho, true);

        assert!(caminho.exists());

        let _ = std::fs::remove_dir_all(&pasta);
    }
}
