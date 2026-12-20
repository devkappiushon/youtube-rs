<div align="center">
  <a href="https://youtube-rs.gettarane.workers.dev/"><img src="assets/icon/icon.png" width="112" alt="youtube-rs crab icon"></a>
  <h1>youtube-rs</h1>
  <p><strong>Watch videos, browse Shorts and switch to Music in one native desktop app.</strong></p>
  <p><a href="https://youtube-rs.gettarane.workers.dev/">Website</a> · <a href="https://github.com/manish0467/youtube-rs/releases/tag/v0.5.0-beta.4.playback.5">Download the beta</a> · <a href="https://youtube-rs.gettarane.workers.dev/#release">Join the waitlist</a> · <a href="CHANGELOG.md">Changelog</a></p>
  <p>Rust · egui · libmpv &nbsp; | &nbsp; <a href="https://github.com/manish0467/youtube-rs/releases"><strong>3 package downloads</strong></a> across all releases as of December 21, 2026</p>
</div>

![Watch with an Up Next queue and theater, captions and mini-player controls](docs/readme/desktop/watch.png)

## Install the beta

[0.5.0-beta.4.playback.5](https://github.com/manish0467/youtube-rs/releases/tag/v0.5.0-beta.4.playback.5) adds automatic recovery for interrupted videos and Shorts. Downloads require repository access while the beta is private. [Verify the checksum](docs/distribution.md#check-your-download) before installing.

| Platform | Choose a package |
| --- | --- |
| Windows x64 | [Installer](https://github.com/manish0467/youtube-rs/releases/download/v0.5.0-beta.4.playback.5/youtube-rs-setup-x86_64.exe) or [portable ZIP](https://github.com/manish0467/youtube-rs/releases/download/v0.5.0-beta.4.playback.5/youtube-rs-windows-x86_64.zip). Both are unsigned. |
| macOS on Apple silicon | [DMG](https://github.com/manish0467/youtube-rs/releases/download/v0.5.0-beta.4.playback.5/youtube-rs-macos-arm64.dmg) or [ZIP](https://github.com/manish0467/youtube-rs/releases/download/v0.5.0-beta.4.playback.5/youtube-rs-macos-arm64.zip). Ad hoc signed without Apple notarization. |
| Ubuntu / Debian x86_64 | [Download the DEB](https://github.com/manish0467/youtube-rs/releases/download/v0.5.0-beta.4.playback.5/youtube-rs-linux-x86_64.deb) and run `sudo apt install ./youtube-rs-linux-x86_64.deb` in the download folder. |
| Arch / EndeavourOS x86_64 | [Arch package](https://github.com/manish0467/youtube-rs/releases/download/v0.5.0-beta.4.playback.5/youtube-rs-bin-0.5.0beta.4.playback.5-1-x86_64.pkg.tar.zst) · [Install with pacman](docs/distribution.md#arch-linux) |
| Fedora / openSUSE x86_64 | [RPM](https://github.com/manish0467/youtube-rs/releases/download/v0.5.0-beta.4.playback.5/youtube-rs-0.5.0.beta.4.playback.5-1.x86_64.rpm) · [Install with DNF or Zypper](docs/distribution.md#fedora-and-opensuse) |
| Other Linux x86_64 | [AppImage](https://github.com/manish0467/youtube-rs/releases/download/v0.5.0-beta.4.playback.5/youtube-rs-linux-x86_64.AppImage) or [tarball](https://github.com/manish0467/youtube-rs/releases/download/v0.5.0-beta.4.playback.5/youtube-rs-linux-x86_64.tar.gz). See [runtime requirements](docs/distribution.md#linux-packages). |

The Arch and RPM packages were built locally from the release tarball. Use [their separate checksums](https://github.com/manish0467/youtube-rs/releases/download/v0.5.0-beta.4.playback.5/SHA256SUMS-linux-extra.txt). Installation on the target distributions is still pending.

## Explore the app

Pin a tutorial above your editor with **Alt+P**, or press **I** to keep watching while you browse. Press **Ctrl+Shift+Y** to switch between video and Music.

| Home | Music |
| --- | --- |
| [![Video feed with topic filters and subscriptions](docs/readme/desktop/home.png)](docs/readme/desktop/home.png) | [![Music mixes, albums and playback queue](docs/readme/desktop/music.png)](docs/readme/desktop/music.png) |
| Hover to preview a video and scrub through its timeline. | Find a mix, queue an album or return to a playlist. |
| **Shorts** | **Keyboard shortcuts** |
| [![Shorts player with channel details below the clip](docs/readme/desktop/shorts.png)](docs/readme/desktop/shorts.png) | [![Keyboard guide for playback, navigation and Shorts](docs/readme/desktop/shortcuts.png)](docs/readme/desktop/shortcuts.png) |
| Use ↑ and ↓ to switch clips and C to open comments. | Press **?** to bring up the guide inside the app. |

Testing a build? Start with the [beta checklist](docs/beta-4-tests.md). See [troubleshooting](docs/distribution.md#troubleshooting) before reporting playback issues.

## Keyboard Shortcuts

Press `?` for the shortcut guide. Leave text fields and dismiss dialogs before using window shortcuts. On macOS use Command for the sidebar and mode switch, and Option for pinning.

| Key | Action |
| --- | --- |
| `Space` / `K` | Play / Pause (Watch & Shorts) |
| `J` / `L` | Seek back / forward 10 seconds |
| `←` / `→` | Seek back / forward 5 seconds |
| `0`–`9` | Jump to 0%–90% of video |
| `,` / `.` | Frame step backward / forward |
| `<` / `>` (`Shift+,` / `Shift+.`) | Decrease / increase playback speed |
| `↑` / `↓` | Volume up / down 5% (Watch) · Previous / Next Short (Shorts) |
| `M` | Mute / Unmute (Watch & Shorts) |
| `C` | Toggle Captions (Watch) · Toggle Comments (Shorts) |
| `T` | Toggle Theater mode |
| `F` | Toggle Fullscreen |
| `Alt+P` | Pin the active Watch video or restore its window |
| `I` | Minimize to corner Mini-Player |
| `Shift+N` / `Shift+P` | Next / Previous video in queue |
| `/` | Focus Search bar from anywhere |
| `Shift+?` | Open Keyboard Shortcuts modal |
| `Alt+←` / `Alt+→` | Back / Forward page navigation |
| `Ctrl+R` / `F5` | Refresh current feed |
| `Ctrl+B` | Toggle the sidebar or the Watch drawer |
| `Ctrl+Shift+Y` | Switch between video and Music |
| `Esc` | Close modal / Exit Fullscreen or OS PiP |

---

## Building from Source

### Prerequisites
- **Rust** (stable toolchain)
- **libmpv** development library:
  - **Arch Linux:** `sudo pacman -S mpv`
  - **Ubuntu / Debian:** `sudo apt install libmpv-dev`
  - **Fedora:** `sudo dnf install mpv-libs-devel`
  - **macOS (Homebrew):** `brew install mpv`

### Build & Run
```sh
git clone https://github.com/manish0467/youtube-rs.git
cd youtube-rs
cargo run --locked --release
```

### Run Tests & Lint
```sh
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

---

## Contribute

Read [CONTRIBUTING](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md). For packaging and release work, see [building packages](docs/releasing.md) and the [launch checklist](docs/launch.md).

## Credits and license

Based on [ytm-rs](https://github.com/grapedjuice/ytm-rs) by grapedjuice and contributors. Distributed under [GPL-3.0-only](LICENSE). See [NOTICE](NOTICE) and [third-party components](THIRD_PARTY.md).

Independent of Google and YouTube. See [names and artwork](TRADEMARK.md) and [privacy](PRIVACY.md). The website counts opted-in desktop sessions. [Choose beta invitations or a release email](https://youtube-rs.gettarane.workers.dev/#release).
