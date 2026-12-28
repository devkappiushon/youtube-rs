# Third-party components

See the [0.5.0 native library review](docs/native-0.5.0.md) for source matches and outstanding checks.

The source archive includes [local Rust dependency changes](vendor/README.md) with the upstream license files.

The accompanying THIRD_PARTY.txt lists Cargo packages, declared licenses, upstream links and available notice files for this build. The lockfile records exact Rust versions. Patched crates are in vendor/.

| Component | Distribution | Source and notices |
| --- | --- | --- |
| mpv and FFmpeg | The Windows packages use the [20261210 libmpv SDK](https://github.com/shinchiro/mpv-winbuild-cmake/releases/tag/20261210). The macOS packages include Homebrew libraries. The AppImage includes libmpv. The Linux tarball and Debian package use system libraries. | [mpv](https://github.com/mpv-player/mpv), [FFmpeg](https://ffmpeg.org/), [Windows builds](https://github.com/shinchiro/mpv-winbuild-cmake), [Homebrew](https://formulae.brew.sh/formula/mpv) |
| GTK and WebKitGTK | Linux system libraries | [GTK](https://www.gtk.org/), [WebKit](https://webkit.org/) |

For releases with `rsht-source.tar.gz`, download it alongside the binaries and verify it with SHA256SUMS.txt. Extract it to find the desktop revision, build scripts and Rust sources in crates/ and vendor/. The native-sources/ folder contains the seven files in the [source manifest](packaging/native/sources.sha256). GitHub archives use the commit hash followed by .tar.gz. This covers the Windows mpv and FFmpeg sources and build recipes, the AppImage runtime and Ubuntu mpv source package. It excludes other codec dependencies and Homebrew sources. Older versions use [tagged sources](https://github.com/manish0467/youtube-rs/tags). Contact the [maintainer](mailto:alenboshdev@gmail.com) for missing source or notices.

Before public distribution, review missing notices in the inventory, native library licenses, fonts, icons and the corresponding source for the exact bundled versions. The inventory alone does not establish redistribution rights.

## Source and assets

- The desktop app derives from [ytm-rs](https://github.com/grapedjuice/ytm-rs). See [NOTICE](NOTICE) and [LICENSE](LICENSE).
- [Font notices](assets/fonts/) cover DM Sans, Figtree, Google Sans Flex, Instrument Sans, Inter and Lucide. The website also distributes the [Inter license](site/public/fonts/LICENSE-inter.txt).
- The embedded [yt-dlp EJS](https://github.com/yt-dlp/ejs) files carry Unlicense headers. The library bundle also contains Meriyah and Astring notices. See the [bundle header](assets/ejs/yt.solver.lib.min.js) and [source notes](src/jsc.rs).
- Depending on the machine and action, the app can fetch [yt-dlp](https://github.com/yt-dlp/yt-dlp), [QuickJS](https://github.com/quickjs-ng/quickjs), [Node.js](https://nodejs.org/) or [FFmpeg](https://github.com/eugeneware/ffmpeg-static) separately. Check each artifact's terms before bundling or mirroring it.
- Verify the origin and redistribution rights for the app icon, player glyphs, theme artwork and screenshots separately. See [branding](TRADEMARK.md).

## Native source records for 0.5.0

- **Windows** ships libmpv-2.dll from the pinned SDK. The DLL identifies [mpv afd386480c](https://github.com/mpv-player/mpv/tree/afd386480c27e8556e9fdef503a9ca82ab754d4f) and [FFmpeg a08586ab6](https://github.com/FFmpeg/FFmpeg/tree/a08586ab61540afbf523538f6896af8969a22483). See the [build run](https://github.com/shinchiro/mpv-winbuild-cmake/actions/runs/48435676886) and [build recipes](https://github.com/shinchiro/mpv-winbuild-cmake/tree/75033c1e5b207aee88d0c44a5839331ba64dfb5d). The Windows inventory includes upstream license texts. Confirm all codec revisions, flags, patches and corresponding sources before publication. [FFmpeg explains how build options affect licensing](https://ffmpeg.org/legal.html).
- **macOS** includes a candidate library-to-formula mapping and available notices in Contents/Resources/native. Match the installed versions to the recipes and source archives before distribution. Formula metadata can change after installation.
- **Ubuntu-built AppImage** includes the libmpv package copyright and source version in usr/share/doc/youtube-rs. Check the matching [Ubuntu mpv source](https://launchpad.net/ubuntu/+source/mpv) and [AppImage runtime](https://github.com/AppImage/type2-runtime) against the final artifact. The Arch, RPM, Debian and tar packages use system mpv.
