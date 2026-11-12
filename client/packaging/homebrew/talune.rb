cask "talune" do
  version "1.0.0"
  sha256 :no_check

  url "https://github.com/Velora-Audio/talune-client/releases/download/v#{version}/Talune_#{version}_universal.dmg"
  name "Talune"
  desc "Desktop client for Talune"
  homepage "https://github.com/Velora-Audio/talune-client"

  depends_on macos: ">= :sonoma"

  app "Talune.app"

  postflight_steps do
    run "/usr/bin/xattr",
        args: ["-dr", "com.apple.quarantine", "{{appdir}}/Talune.app"],
        must_succeed: false
  end

  uninstall quit: "com.talune.client"

  zap trash: [
    "~/Library/Application Support/Talune",
    "~/Library/Caches/Talune",
    "~/Library/Application Support/com.talune.client",
    "~/Library/Caches/com.talune.client",
    "~/Library/HTTPStorages/com.talune.client",
    "~/Library/Preferences/com.talune.client.plist",
    "~/Library/Saved Application State/com.talune.client.savedState",
    "~/Library/WebKit/com.talune.client",
  ]
end
