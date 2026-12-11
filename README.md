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

---

## Features

### Video Playback (`libmpv`)
- **Hardware-accelerated native playback:** Zero-Electron `libmpv` renderer supporting **AV1, VP9, and H.264 up to 4K60**, plus live HLS streams.
- **YouTube Watch Page overlay:** Smooth bottom fade gradient, full-width red seekbar with **SponsorBlock** segment markers, chapter ticks, **Storyboard frame previews** on hover, frosted Play/Pause & Volume pills, live elapsed/remaining time toggle, active chapter display, Autoplay switch, **CC** caption selector, **⚙ Settings** (Quality, Playback Speed, Multi-language Audio Tracks, Stats for Nerds), Theater mode, and Fullscreen.
- **Auto-PiP on scroll & OS Always-on-Top PiP:** Scrolling down to read descriptions or comments automatically pops the video into a corner mini-player instead of shrinking it. OS Picture-in-Picture launches a borderless, draggable, always-on-top window with transport controls and seekbar.
- **Inline Hover-to-Play:** Hovering over any video card plays a muted inline preview directly inside the 16:9 thumbnail with floating **Mute/Unmute** and **CC** vector controls, an interactive red hover seekbar, and Storyboard frame previews.

### Browsing & Discovery
- **Home, Subscriptions & Channels:** Infinite-scroll 16:9 video grids with category filter chips, animated skeleton loaders, watched-progress red bars, and a collapsible sidebar (`Ctrl+B` / `≡`) with subscribed channels and unread dots.
- **YouTube Shorts Player:** Dedicated vertical 9:16 Shorts experience with mouse-wheel / arrow-key navigation, adaptive slim/wide layout, frosted volume slider pill, playback settings menu, and inline comments.
- **Watch History, Playlists, Watch Later & Liked Videos:** Date-grouped Watch History with Shorts shelves and search/filter chips; sticky full-height gradient hero cards with **Play all** and **Shuffle** queue support for playlists.
- **Search with Filters:** Search across YouTube with filters (`All`, `Videos`, `Today`, `This week`, `Under 4 min`, `Over 20 min`, `Live`, `Most viewed`).

### Account, Social & Utilities
- **Google Sign-in & Watch History Sync:** Syncs subscriptions, notifications, Watch Later, Liked Videos, playlists, and cross-device watch history.
- **Native YouTube Comments & Live Chat:** Loads video comments directly below the description with clickable timestamps and pagination, plus live chat polling on active livestreams.
- **YouTube-Style `Save to...` & Notifications:** Floating `Save to...` playlist popover with cover thumbnails, bookmark states, inline **`+ New playlist`** creation, and bottom-left thumbnail saved toasts; monochrome bell icon with unread notifications inbox.
- **Return YouTube Dislike & Offline Downloads:** Displays dislike counts alongside likes and lets you download videos locally to `~/Videos/yt-rs/`.
- **Reversible Music Mode:** One-click **Switch to Music** in the sidebar switches cleanly to full YouTube Music mode (synced lyrics, equalizer, crossfade, Listen Together) and back anytime.

---

## Keyboard Shortcuts (Watch Page)

| Key | Action |
| --- | --- |
| `Space` / `K` | Play / Pause |
| `J` / `L` | Seek back / forward 10 seconds |
| `←` / `→` | Seek back / forward 5 seconds |
| `0`–`9` | Jump to 0%–90% of video |
| `,` / `.` | Frame step backward / forward |
| `<` / `>` (`Shift+,` / `Shift+.`) | Decrease / increase playback speed |
| `↑` / `↓` | Volume up / down 5% |
| `M` | Mute / Unmute |
| `C` | Toggle Captions (CC) |
| `T` | Toggle Theater mode |
| `F` | Toggle Fullscreen |
| `I` | Minimize to corner Mini-Player |
| `Shift+N` / `Shift+P` | Next / Previous video in queue |
| `Ctrl+B` | Toggle sidebar |
| `Esc` | Exit Fullscreen / OS PiP |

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
