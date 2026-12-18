<div align="center">
  <h1>youtube-rs</h1>
  <p><strong>A fast, native YouTube desktop client written in Rust.</strong></p>
  <p>Powered by <code>libmpv</code>, <code>egui</code>, and YouTube's InnerTube API — no Electron, no embedded browser, with a built-in reversible toggle for YouTube Music.</p>

  <p>
    <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20libmpv%20%2B%20egui-ff2020?style=flat-square" alt="Rust + libmpv + egui">
    <img src="https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-333?style=flat-square" alt="Platforms">
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-333?style=flat-square" alt="License: GPL-3.0"></a>
  </p>
</div>

<p align="center">
  <img src="docs/readme/yt/home-hover.jpg" alt="youtube-rs Home feed with inline hover-to-play preview, Mute/CC controls, and interactive hover seekbar" width="100%">
</p>

<p align="center">
  <img src="docs/readme/yt/watch-page.jpg" alt="youtube-rs Watch page with native libmpv playback, SponsorBlock seekbar, and Up Next sidebar" width="100%">
</p>

---

## Install and get help

[Download a release](https://github.com/manish0467/youtube-rs/releases) · [Install, verify or troubleshoot](docs/distribution.md) · [Changes and known issues](CHANGELOG.md) · [Build a local package](docs/releasing.md)

## Benchmarks (RAM & Processes)

Most desktop YouTube clients wrap the full web app in Electron or a browser tab. `youtube-rs` renders natively with `egui` + `libmpv` in a single process:

| Metric | `youtube-rs` (`--release`) | Google Chrome | Chromium |
| --- | --- | --- | --- |
| **Memory (RSS)** | **~241 MB** | ~1,084 MB | ~2,152 MB |
| **Processes** | **1** | 11 | 15 |
| **Release Binary Size** | **53 MB** | — | — |
| **Embedded Browser / Electron** | **No** | Yes | Yes |

<sub>Measured on Linux 7.3 (`11th Gen Intel Core i5-1155G7`, `Mesa Intel Iris Xe Graphics`) via `/proc/&lt;pid&gt;/status` (`VmRSS`) and `ps`: `youtube-rs` release build with Home feed &amp; OpenGL renderer loaded vs. active Chrome and Chromium browser sessions on the same machine.</sub>

---

## Features

### Video Playback (`libmpv`)
- **Native `libmpv` video player:** Supports **AV1, VP9, and H.264 up to 4K60**, plus live HLS streams, with multi-threaded software decoding (`dav1d`/FFmpeg) to avoid GPU driver VA-API artifacts.
- **YouTube Watch Page overlay:** Smooth bottom black fade gradient, full-width red seekbar with **SponsorBlock** segment markers, chapter ticks, **Storyboard frame previews** on hover, frosted Play/Pause & hover-expanding Volume slider, live elapsed/remaining time toggle, active chapter display, Autoplay switch, one-click **CC** toggle, Theater mode, and Fullscreen.
- **In-Player Glass Settings Panel (`⚙`):** Translucent YouTube-style settings menu with **Stable Volume** (`dynaudnorm`), **Ambient mode**, **Subtitles/CC**, working **Sleep timer** (`10`–`60 min`), **Playback speed**, **Quality**, **Multi-language Audio Tracks**, and **Stats for Nerds**.
- **Auto-PiP on scroll & OS Always-on-Top PiP:** Scrolling down to read descriptions or comments automatically moves the video into a floating corner mini-player instead of shrinking it. Pressing `P` or clicking PiP launches a borderless, draggable, always-on-top window with transport controls and seekbar.
- **Inline Hover-to-Play:** Hovering over any video card plays a muted inline preview directly inside the 16:9 thumbnail with curved circular **Mute/Unmute** and **CC** controls, an interactive red hover seekbar, and Storyboard frame previews.

### Browsing & Discovery
- **Home, Subscriptions & Channels:** Infinite-scroll 16:9 video grids with category filter chips, animated skeleton loaders, watched-progress red bars, and a collapsible sidebar (`Ctrl+B` / `≡`) with subscribed channels and unread dots.
- **YouTube Shorts Player:** Dedicated vertical 9:16 Shorts experience with mouse-wheel / arrow-key navigation, adaptive slim/wide layout, frosted volume slider pill, playback settings menu, and inline comments.
- **Watch History, Playlists, Watch Later & Liked Videos:** Date-grouped Watch History with Shorts shelves and search/filter chips; sticky full-height gradient hero cards with **Play all** and **Shuffle** queue support for playlists.
- **Search with Filters:** Search across YouTube with filters (`All`, `Videos`, `Today`, `This week`, `Under 4 min`, `Over 20 min`, `Live`, `Most viewed`).

### Account, Social & Utilities
- **Google Sign-in & Watch History Sync:** Syncs subscriptions, notifications, Watch Later, Liked Videos, playlists, and cross-device watch history.
- **Native YouTube Comments & Live Chat:** Loads video comments directly below the description with clickable timestamps and pagination, plus live chat polling on active livestreams.
- **YouTube-Style `Save to...` & Notifications:** Floating `Save to...` playlist popover with cover thumbnails, bookmark states, inline **`+ New playlist`** creation, and bottom-left thumbnail saved toasts; monochrome vector bell icon with unread notifications inbox.
- **Return YouTube Dislike & Offline Downloads:** Displays dislike counts alongside likes and lets you download videos locally to `~/Videos/yt-rs/`.
- **Reversible Music Mode:** One-click **Switch to Music** in the sidebar switches cleanly to full YouTube Music mode (synced lyrics, equalizer, crossfade, Listen Together) and back anytime.

---

## Keyboard Shortcuts

Press **`Shift+?`** anywhere in the app to open the built-in Keyboard Shortcuts cheat sheet.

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
| `P` | Toggle OS Always-on-Top PiP |
| `I` | Minimize to corner Mini-Player |
| `Shift+N` / `Shift+P` | Next / Previous video in queue |
| `/` | Focus Search bar from anywhere |
| `Shift+?` | Open Keyboard Shortcuts modal |
| `Alt+←` / `Alt+→` | Back / Forward page navigation |
| `Ctrl+R` / `F5` | Refresh current feed |
| `Ctrl+B` | Toggle sidebar |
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
cargo run --release
```

### Run Tests & Lint
```sh
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked -- innertube::tests player::tests yt::tests
```

---

## Acknowledgements & License

Built on top of [ytm-rs](https://github.com/grapedjuice/ytm-rs) and licensed under the **GNU General Public License v3.0** — see [LICENSE](LICENSE) for details.
