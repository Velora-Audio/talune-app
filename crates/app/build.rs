//! Ícone do executável no Windows: embute `packaging/windows/talune.ico`
//! como recurso do binário, mas só quando o alvo é Windows. O `cfg!` de
//! build script falaria do host (quem compila), não do alvo — por isso o
//! gate lê `CARGO_CFG_TARGET_OS` em runtime. No Linux/macOS não faz nada.
//! Se o `windres` não estiver disponível, vira `cargo:warning`, nunca erro
//! de build: o executável sai sem ícone em vez de não sair.

use std::env;

fn main() {
    println!("cargo:rerun-if-changed=../../packaging/windows/talune.ico");
    println!("cargo:rerun-if-env-changed=WINDRES");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let mut recurso = winresource::WindowsResource::new();
    recurso.set_icon("../../packaging/windows/talune.ico");
    recurso.set("ProductName", "Talune");
    // O nome do windres varia com o mingw do ambiente; só força o caminho
    // quando quem invoca o cargo apontou um explicitamente.
    if let Ok(windres) = env::var("WINDRES")
        && !windres.is_empty()
    {
        recurso.set_windres_path(&windres);
    }
    if let Err(erro) = recurso.compile() {
        println!("cargo:warning=winresource não embutiu o ícone: {erro}");
    }
}
