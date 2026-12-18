# Third-party components

The accompanying THIRD_PARTY.txt lists Cargo packages, declared licenses, upstream links and available notice files for this build. The lockfile records exact Rust versions. Patched crates are in vendor/.

| Component | Distribution | Source and notices |
| --- | --- | --- |
| mpv and FFmpeg | The Windows packages use the [20261210 libmpv SDK](https://github.com/shinchiro/mpv-winbuild-cmake/releases/tag/20261210). The macOS packages include Homebrew libraries. The AppImage includes libmpv. The Linux tarball and Debian package use system libraries. | [mpv](https://github.com/mpv-player/mpv), [FFmpeg](https://ffmpeg.org/), [Windows builds](https://github.com/shinchiro/mpv-winbuild-cmake), [Homebrew](https://formulae.brew.sh/formula/mpv) |
| GTK and WebKitGTK | Linux system libraries | [GTK](https://www.gtk.org/), [WebKit](https://webkit.org/) |

Before public distribution, review missing notices in the inventory, native library licenses, fonts, icons and the corresponding source for the exact bundled versions. The inventory alone does not establish redistribution rights.
