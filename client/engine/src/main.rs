#[cfg(not(any(windows, target_os = "macos")))]
compile_error!("taluned-win runs on Windows; macOS uses MacEngine in-process, never this binary");

#[cfg(windows)]
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    taluned_win::run().await
}

#[cfg(target_os = "macos")]
fn main() -> anyhow::Result<()> {
    anyhow::bail!("taluned-win is Windows-only; macOS uses MacEngine in-process")
}
