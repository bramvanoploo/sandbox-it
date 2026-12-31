cask "sandbox-it" do
  version "0.5.2"
  sha256 "afc9f0bf72d28a5c7dc836567132856a04255cab657be3b5fcf604e68466c2ad"

  url "https://github.com/bramvanoploo/sandbox-it/releases/download/v#{version}/Sandbox-It_#{version}_universal.dmg",
      verified: "github.com/bramvanoploo/sandbox-it/"
  name "Sandbox-It"
  desc "Run desktop apps and AI agents inside OS sandbox profiles"
  homepage "https://github.com/bramvanoploo/sandbox-it"

  livecheck do
    url :url
    strategy :github_latest
  end

  auto_updates true
  depends_on :macos

  app "Sandbox-It.app"

  zap trash: [
    "~/Library/Application Support/sandbox-it",
    "~/Library/Caches/sandbox-it",
    "~/Library/LaunchAgents/com.sandbox-it.app.plist",
  ]
end

# Per-release update: bump `version`, and replace `sha256` with the hash of the
# new Sandbox-It_<version>_universal.dmg asset:
#   curl -sL https://github.com/bramvanoploo/sandbox-it/releases/download/v<version>/
#       Sandbox-It_<version>_universal.dmg | shasum -a 256
# Releases are not notarized; Homebrew installs do not set com.apple.quarantine,
# so no extra step is needed here.
