# Homebrew Cask template (ready for a tap or homebrew-cask once public)
cask "youtube-rs" do
  version "0.5.0-beta.1"
  sha256 "REPLACE_WITH_SHA256_FROM_RELEASE"

  url "https://github.com/manish0467/youtube-rs/releases/download/v#{version}/youtube-rs-macos-arm64.dmg"
  name "youtube-rs"
  desc "Native Rust desktop client for YouTube and YouTube Music powered by libmpv"
  homepage "https://github.com/manish0467/youtube-rs"

  depends_on arch: :arm64
  depends_on macos: ">= :ventura"

  app "YouTube.app"

  zap trash: [
    "~/Library/Application Support/youtube-rs",
    "~/Library/Caches/youtube-rs",
  ]
end
