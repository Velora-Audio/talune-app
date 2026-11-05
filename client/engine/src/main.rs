#[cfg(not(windows))]
compile_error!("taluned-win runs on Windows; the macOS engine root lives in the mobile plugin");

#[cfg(windows)]
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    taluned_win::run().await
}
