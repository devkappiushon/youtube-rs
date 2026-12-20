# Third-party components

The accompanying THIRD_PARTY.txt lists Cargo packages, declared licenses, upstream links and available notice files for this build. The lockfile records exact Rust versions. Patched crates are in vendor/.

| Component | Distribution | Source and notices |
| --- | --- | --- |
| mpv and FFmpeg | The Windows packages use the [20261210 libmpv SDK](https://github.com/shinchiro/mpv-winbuild-cmake/releases/tag/20261210). The macOS packages include Homebrew libraries. The AppImage includes libmpv. The Linux tarball and Debian package use system libraries. | [mpv](https://github.com/mpv-player/mpv), [FFmpeg](https://ffmpeg.org/), [Windows builds](https://github.com/shinchiro/mpv-winbuild-cmake), [Homebrew](https://formulae.brew.sh/formula/mpv) |
| GTK and WebKitGTK | Linux system libraries | [GTK](https://www.gtk.org/), [WebKit](https://webkit.org/) |

Before public distribution, review missing notices in the inventory, native library licenses, fonts, icons and the corresponding source for the exact bundled versions. The inventory alone does not establish redistribution rights.

## Source and assets

- The desktop app derives from [ytm-rs](https://github.com/grapedjuice/ytm-rs). See [NOTICE](NOTICE) and [LICENSE](LICENSE).
- [Font notices](assets/fonts/) cover DM Sans, Figtree, Google Sans Flex, Instrument Sans, Inter and Lucide. The website also distributes the [Inter license](site/public/fonts/LICENSE-inter.txt).
- The embedded [yt-dlp EJS](https://github.com/yt-dlp/ejs) files carry Unlicense headers. The library bundle also contains Meriyah and Astring notices. See the [bundle header](assets/ejs/yt.solver.lib.min.js) and [source notes](src/jsc.rs).
- Depending on the machine and action, the app can fetch [yt-dlp](https://github.com/yt-dlp/yt-dlp), [QuickJS](https://github.com/quickjs-ng/quickjs), [Node.js](https://nodejs.org/) or [FFmpeg](https://github.com/eugeneware/ffmpeg-static) separately. Check each artifact's terms before bundling or mirroring it.
- Verify the origin and redistribution rights for the app icon, player glyphs, theme artwork and screenshots separately. See [branding](TRADEMARK.md).
