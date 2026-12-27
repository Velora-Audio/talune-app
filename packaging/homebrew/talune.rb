# Tap interno do talune-app: `brew tap talune-app/homebrew` usa este diretório
# (`packaging/homebrew/`). Fórmula do cliente TIDAL para Linux e macOS.
# Bottles são gerados no CI de release; sem rede de release aqui, só o fonte.
class Talune < Formula
  desc "Cliente TIDAL nativo para desktop"
  homepage "https://github.com/Velora-Audio/talune-app"
  version "0.1.0"

  on_linux do
    url "https://github.com/Velora-Audio/talune-app/releases/download/v0.1.0/talune-0.1.0-x86_64-linux.tar.gz"
    sha256 "ba0ec432165bd26dcbe2401cbf7785bbed09bd46c4cddfef93c478b04bb9fed6"
  end

  # O tarball mac é publicado pelo CI de release (cargo build --release
  # --target aarch64-apple-darwin empacotado como tar); o .app/.dmg local
  # (scripts/build-macos-app.sh) é distribuído pelo Cask, não por este tarball.
  on_macos do
    url "https://github.com/Velora-Audio/talune-app/releases/download/v0.1.0/talune-0.1.0-aarch64-macos.tar.gz"
    sha256 "REPLACE_WITH_RELEASE_SHA256_MACOS"
  end

  depends_on "fontconfig" => :recommended

  def install
    bin.install "talune"
  end

  test do
    assert_match "talune", shell_output("#{bin}/talune --version")
  end
end
