//! Ícone do executável no Windows (Task 5): o `.ico` empacotado precisa
//! ser um ICO válido e o `build.rs` precisa embuti-lo só no alvo Windows,
//! checando `CARGO_CFG_TARGET_OS` em runtime (não `cfg!`, que no build
//! script falaria do host, não do alvo).

use std::path::PathBuf;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("raiz do repo")
}

#[test]
fn ico_empacotado_existe_e_eh_valido() {
    let ico = raiz().join("packaging/windows/talune.ico");
    let bytes = std::fs::read(&ico).unwrap_or_else(|e| panic!("lendo {}: {e}", ico.display()));
    assert!(bytes.len() > 6, "ico truncado: {} bytes", bytes.len());
    // Cabeçalho ICONDIR: reservado (0), tipo 1 (ícone), contagem >= 1.
    assert_eq!(u16::from_le_bytes([bytes[0], bytes[1]]), 0);
    assert_eq!(u16::from_le_bytes([bytes[2], bytes[3]]), 1, "tipo ICONDIR");
    assert!(
        u16::from_le_bytes([bytes[4], bytes[5]]) >= 1,
        "contagem de imagens"
    );
}

#[test]
fn build_rs_embete_icone_so_no_windows() {
    let build = raiz().join("crates/app/build.rs");
    let fonte = std::fs::read_to_string(&build)
        .unwrap_or_else(|e| panic!("lendo {}: {e}", build.display()));
    assert!(
        fonte.contains("CARGO_CFG_TARGET_OS"),
        "gate pelo alvo em runtime"
    );
    assert!(fonte.contains("\"windows\""), "alvo windows");
    assert!(fonte.contains("winresource"), "recurso via winresource");
    assert!(fonte.contains("talune.ico"), "ícone empacotado");
    assert!(fonte.contains("ProductName"), "metadado do recurso");
    assert!(
        fonte.contains("cargo:warning="),
        "falha do windres vira aviso, não erro de build"
    );
    assert!(
        !fonte.contains("cfg!(target_os"),
        "cfg! no build script fala do host, não do alvo"
    );
}
