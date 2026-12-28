# Desktop notice review

For the current draft, see the [0.5.0 native library review](native-0.5.0.md).

The original Linux scan flagged 46 missing top-level files, listed below for traceability. The Windows and macOS scans added 5 and 30 respectively. [Supplemental index](../packaging/licenses/index.json) maps those 81 package versions to license material. [The generator](../packaging/notices.py) also collects embedded font licenses, Cisco's OpenH264 license and nested QuickJS notices.

| Target | Cargo packages including build and test dependencies | Without collected material |
| --- | ---: | ---: |
| x86_64-unknown-linux-gnu | 577 | 0 |
| x86_64-pc-windows-msvc | 446 | 0 |
| aarch64-apple-darwin | 462 | 0 |

Recheck with `python3 packaging/notices.py --target TARGET --output dist/TARGET.txt` after a lockfile change. These counts describe metadata, not the contents or compliance of final binaries.

## Evidence to check before distribution

- Most files came from repository roots at revisions recorded in the published crates. Where identical files served multiple revisions, the index points to the same local copy. Keep the exact upstream revisions in the index.
- Seven egui entries use matching workspace license texts from the same release because the recorded commit was unavailable. The two enum-map packages, intl_pluralrules, libappindicator-sys and smptera-format-identifiers-rust use their declared Apache-2.0 option. Check for additional upstream attributions.
- The OpenH264 wrapper attribution follows its README and uses the BSD-2-Clause terms. Verify this separately from the Cisco library. The block and dispatch MIT attributions use Steven Sheldon's authorship in Cargo manifests. The malloc_buf text came from the default branch. Verify these with upstream before treating them as exact historical notices.
- Review the [objc2 SDK note](../packaging/licenses/objc2-LICENSE.md.txt) and confirm applicable Apple SDK conditions. Check native mpv, FFmpeg, packaged helper tools, fonts and media independently. See [distribution review](release-review.md).
- For Symphonia, retain the MPL text and the exact sources. See the [Mozilla distribution FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/). The new source archive includes the locked crates.

## Original Linux findings

Package | Declared license | Upstream
--- | --- | ---
accesskit 0.25.2 | MIT OR Apache-2.0 | https://github.com/AccessKit/accesskit
accesskit_atspi_common 0.21.1 | MIT OR Apache-2.0 | https://github.com/AccessKit/accesskit
accesskit_consumer 0.39.2 | MIT OR Apache-2.0 | https://github.com/AccessKit/accesskit
accesskit_unix 0.24.1 | MIT OR Apache-2.0 | https://github.com/AccessKit/accesskit
accesskit_winit 0.34.2 | Apache-2.0 | https://github.com/AccessKit/accesskit
dasp_sample 0.11.0 | MIT OR Apache-2.0 | https://github.com/rustaudio/sample.git
defmt-parser 1.0.0 | MIT OR Apache-2.0 | https://github.com/knurling-rs/defmt
dlopen2 0.8.2 | MIT | https://github.com/OpenByteDev/dlopen2
dlopen2_derive 0.4.3 | MIT | https://github.com/OpenByteDev/dlopen2
ecolor 0.37.0 | MIT OR Apache-2.0 | https://github.com/emilk/egui
eframe 0.37.0 | MIT OR Apache-2.0 | https://github.com/emilk/egui/tree/main/crates/eframe
egui 0.37.0 | MIT OR Apache-2.0 | https://github.com/emilk/egui
egui-wgpu 0.37.0 | MIT OR Apache-2.0 | https://github.com/emilk/egui/tree/main/crates/egui-wgpu
egui-winit 0.37.0 | MIT OR Apache-2.0 | https://github.com/emilk/egui/tree/main/crates/egui-winit
egui_extras 0.37.0 | MIT OR Apache-2.0 | https://github.com/emilk/egui
egui_glow 0.37.0 | MIT OR Apache-2.0 | https://github.com/emilk/egui/tree/main/crates/egui_glow
egui_system_font_provider 0.37.0 | MIT OR Apache-2.0 | https://github.com/emilk/egui/tree/main/crates/egui_system_font_provider
emath 0.37.0 | MIT OR Apache-2.0 | https://github.com/emilk/egui/tree/main/crates/emath
enum-map 3.1.0 | MIT OR Apache-2.0 | https://codeberg.org/sugar700/enum-map
enum-map-derive 1.0.1 | MIT OR Apache-2.0 | https://codeberg.org/sugar700/enum-map
epaint_default_fonts 0.37.0 | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 | https://github.com/emilk/egui/tree/main/crates/epaint_default_fonts
fluent-langneg 0.13.1 | Apache-2.0 OR MIT | https://github.com/projectfluent/fluent-langneg-rs
fluent-template-macros 0.15.1 | MIT/Apache-2.0 | https://github.com/XAMPPRocky/fluent-templates
gl_generator 0.14.0 | Apache-2.0 | https://github.com/brendanzab/gl-rs/
intl_pluralrules 7.0.2 | Apache-2.0/MIT | https://github.com/zbraniecki/pluralrules
khronos_api 3.1.0 | Apache-2.0 | https://github.com/brendanzab/gl-rs/
libappindicator-sys 0.9.0 | Apache-2.0 OR MIT |
lofty 0.25.5 | MIT OR Apache-2.0 | https://github.com/Serial-ATA/lofty-rs
lofty_attr 0.13.0 | MIT OR Apache-2.0 | https://github.com/Serial-ATA/lofty-rs
ogg_pager 0.8.0 | MIT OR Apache-2.0 | https://github.com/Serial-ATA/lofty-rs
openh264 0.8.1 | BSD-2-Clause | https://github.com/ralfbiedert/openh264-rust
openh264-sys2 0.8.1 | BSD-2-Clause | https://github.com/ralfbiedert/openh264-rust
profiling 1.0.18 | MIT OR Apache-2.0 | https://github.com/aclysma/profiling
rquickjs-core 0.15.0 | MIT | https://github.com/DelSkayn/rquickjs.git
rquickjs-sys 0.15.0 | MIT | https://github.com/DelSkayn/rquickjs.git
smptera-format-identifiers-rust 0.4.0 | MIT/Apache-2.0 | https://github.com/dholroyd/smptera-format-identifiers-rust
spirv 0.4.0+sdk-1.4.341.0 | Apache-2.0 | https://github.com/gfx-rs/rspirv
symphonia 0.5.5 | MPL-2.0 | https://github.com/pdeljanov/Symphonia
symphonia-bundle-mp3 0.5.5 | MPL-2.0 | https://github.com/pdeljanov/Symphonia
symphonia-codec-aac 0.5.5 | MPL-2.0 | https://github.com/pdeljanov/Symphonia
symphonia-core 0.5.5 | MPL-2.0 | https://github.com/pdeljanov/Symphonia
symphonia-format-isomp4 0.5.5 | MPL-2.0 | https://github.com/pdeljanov/Symphonia
symphonia-format-mkv 0.5.5 | MPL-2.0 | https://github.com/pdeljanov/Symphonia
symphonia-format-ogg 0.5.5 | MPL-2.0 | https://github.com/pdeljanov/Symphonia
symphonia-metadata 0.5.5 | MPL-2.0 | https://github.com/pdeljanov/Symphonia
symphonia-utils-xiph 0.5.5 | MPL-2.0 | https://github.com/pdeljanov/Symphonia

## 0.5.0 candidate findings

The three target counts above were reproduced after the GTK and keyring patches. The counts describe Rust packages only.

- Windows SDK SHA-256 `9f7cb0c52e4e1297aa5ab2e33fe59273b81646a8d93b9361042d8d4c875d3af5` and extracted DLL SHA-256 `0cdea144d82472c0fa7b74e6184d30cbea123d2bcad9f4f8dec9bded4fccb62a` matched the reviewed files. The SDK archive lacked license files. The generator now includes the upstream mpv and FFmpeg texts on Windows. [Source revisions and build recipes](../THIRD_PARTY.md#native-source-records-for-050) are starting points. Verify the statically linked codec sources, patches and exact build configuration before distributing.
- The local Arch AppImage uses system mpv 0.42.0-3 and the [pinned runtime revision](https://github.com/AppImage/type2-runtime/tree/fedfad51acc2860b2916a1eef32ba4a500ff31ef). Ubuntu CI packages a different libmpv. Preserve the exact Ubuntu source package, patches and runtime source alongside that build.
- Inspect the final macOS bundle's Contents/Resources/native inventory. Confirm ambiguous matches, missing notices and exact build recipes against each shipped dylib. The installed Homebrew formula can point to a newer version than its keg.
- Check the finished source archive and public download links from a signed-out session before launch. These checks remain open.

### Beta.5 artifact review

The Windows and Apple Silicon ZIP checksums matched the [beta.5 release](https://github.com/manish0467/youtube-rs/releases/tag/v0.5.0-beta.5). The records below apply to those binaries. Repeat the review on the final draft.

- **Windows** — The packaged DLL matched the SDK digest above. All eight upstream mpv and FFmpeg notice files matched the pinned archives. The [build](https://github.com/shinchiro/mpv-winbuild-cmake/actions/runs/48435676886/job/148773759791) and recipe identify GPL, version 3 and OpenSSL options. The recipe alone cannot establish exact revisions for all statically linked dependencies. Obtain the dependency manifest and sources from the builder or rebuild from pinned inputs. Review linkage and preserve dependency notices before publishing.
- **Apple Silicon** — The [build log](https://github.com/manish0467/youtube-rs/actions/runs/51792622571/job/160125024888) and the bundle identify 50 dylibs from 42 formula versions. The [inventory](native-macos-beta.5.json) gives candidate recipes and their license declarations. These are inferred matches, not receipts. FFmpeg was built with GPL, version 3, x264, x265 and OpenSSL enabled. For the draft compare the saved keg recipes against libraries.json, check dependency compatibility and collect missing notices, source archives and patches. Do not reuse the beta inventory for a new bundle.
- **Ubuntu** — The [Linux job](https://github.com/manish0467/youtube-rs/actions/runs/51792622571/job/160125024868) installed mpv 0.37.0-1ubuntu4. The upstream and Debian patch tarballs matched the source descriptor SHA-256 values. The AppImage runtime license matched its pinned source. Review the runtime's embedded musl, libfuse, squashfuse, zstd and zlib versions and notices separately.
