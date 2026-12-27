# Cask do bundle .app macOS (assinatura ad-hoc, sem identidade Apple neste run).
# Instalação: `brew install --cask talune-app/homebrew/talune`.
# Na primeira abertura o Gatekeeper bloqueia o app ad-hoc: ver
# packaging/macos/QUARANTINE.md antes de aprovar em Ajustes > Privacidade.
cask "talune" do
  version "0.1.0"

  url "https://github.com/Velora-Audio/talune-app/releases/download/v#{version}/Talune-#{version}-aarch64.dmg",
      verified: "github.com/Velora-Audio/talune-app/"
  name "Talune"
  desc "Cliente TIDAL nativo para desktop"
  homepage "https://github.com/Velora-Audio/talune-app"

  # Build ad-hoc: sem assinatura Apple, sem sha256 fixo neste run.
  # O release publica o sha256 do .dmg aqui.
  sha256 :no_check

  app "Talune.app"

  zap trash: [
    "~/Library/Application Support/com.talune.client",
    "~/Library/Preferences/com.talune.client.plist",
  ]
end
