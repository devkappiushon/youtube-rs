# Rsht 0.5.0 draft native library review

**Hold for source verification.** All nine packages and rsht-source.tar.gz passed the draft's SHA256SUMS.txt check. The separate macOS supplement passed its own checksum. These checks establish consistency with the draft. They do not establish reproducibility or permission to distribute.

The [additional archive hashes](native-0.5.0.sha256) record SHA-256 and retrieval URL, in addition to the [primary source pins](../packaging/native/sources.sha256). The local review bundle rsht-native-supplement.tar.gz contains the 15 additional archives, selected notices, Alpine recipes and patches, the Mac library inventory and sources.txt mapping hashes to URLs. It has not been uploaded. Verify each archive by digest, since the local file names differ from the URLs.

The [follow-up inventory](native-0.5.0-sources.tsv) covers a second local bundle, rsht-0.5.0-source-evidence.tar. It contains 42 Mac source archives, the installed recipes and library inventory, four Windows archives and the Windows OpenSSL patch. All 46 archive hashes were checked again inside the bundle. The inventory distinguishes a receipt match from an inferred revision. Neither bundle is a complete corresponding source offer.

## Windows x86-64

The ZIP's libmpv-2.dll matches the [20261210 SDK](https://github.com/shinchiro/mpv-winbuild-cmake/releases/tag/20261210) with SHA-256
`0cdea144d82472c0fa7b74e6184d30cbea123d2bcad9f4f8dec9bded4fccb62a`.
Embedded version strings identify these candidate source revisions. The [upstream job](https://github.com/shinchiro/mpv-winbuild-cmake/actions/runs/48435676886/job/148773759791) also records the x265, dav1d and AOM fetches.

| Component | DLL version evidence | Upstream terms to retain |
| --- | --- | --- |
| x264 | r3223 0480cb0 | GPL-2.0-or-later |
| x265 | 4.3+198-758c734c | GPL-2.0-or-later |
| Opus | 1.6.1-130-g2afd661 | BSD and accompanying notices |
| dav1d | 1.5.5-103-g12da134 | BSD-2-Clause |
| libvpx | v1.17.0-128-gae5ba64a | LICENSE and PATENTS |
| SDL | release-2.32.0-273-g0000a4b0 | Zlib |
| AOM | 3.15.3-407-gd273e34f | LICENSE and PATENTS |
| libass | 0.17.5-33-g49f9be0be47a5fc9e0903a80b1e9b353f2b33f29 | ISC |
| libplacebo | 7.387.0-254-gbd81996 | LGPL 2.1 license text |
| SVT-AV1 | v4.3.1-32-g6e501d7 | LICENSE.md, LICENSE-BSD2.md and PATENTS.md |

The DLL identifies OpenSSL 4.2.0-dev. The job fetched master at 3733e3e50. That makes it a candidate, without proof of checkout. The build applies an OpenSSL MinGW patch, included for review. Verify static dependencies and submodules in addition to the parent repositories.

The FFmpeg recipe enables GPL, version 3, x264 and x265. Follow the [FFmpeg licensing guidance](https://ffmpeg.org/legal.html). Obtain the remaining exact transitive sources including FreeType and OpenSSL, build flags and applied patches. If the original inputs cannot be recovered, rebuild from pinned inputs and repeat the binary checks. A revision string cannot identify local patches.

## AppImage x86-64

The binary identifies [type2-runtime fedfad5](https://github.com/AppImage/type2-runtime/tree/fedfad51acc2860b2916a1eef32ba4a500ff31ef). Both archives matched its dependency script pins. Keep libfuse 3.15.0's component-specific LICENSE, LGPL2.txt for the library and GPL terms for covered tools, and squashfuse 0.5.2's BSD-style LICENSE.

The [x86-64 job](https://github.com/AppImage/type2-runtime/actions/runs/39320578745) links mimalloc in addition to FUSE, squashfuse, zlib and zstd. Include mimalloc's MIT notice even though the runtime summary omits it. The four source SHA-512 hashes matched the [Alpine 3.21 recipe snapshot](https://github.com/alpinelinux/aports/tree/8f01bd5af18e4f66b7df105bdd7cab10de2ee1fa) for musl 1.2.5-r11 (see COPYRIGHT), mimalloc2 2.1.7-r0 (MIT), zlib 1.3.2-r1 (Zlib) and zstd 1.5.6-r2 (BSD or GPL). The snapshot was inferred from versions and build date. Verify the runtime can be rebuilt and relinked with a modified libfuse under [LGPL 2.1 section 6](https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html#section6). The only library bundled in usr/lib is libmpv with its symlinks. Its SHA-256 matches the library extracted from [Ubuntu libmpv2 0.37.0-1ubuntu4](https://archive.ubuntu.com/ubuntu/pool/universe/m/mpv/libmpv2_0.37.0-1ubuntu4_amd64.deb) byte for byte (`f2aa472878adee5f44419b6cce90ccecc43bf81595ac16dbf223de190cdead0a`). Both source tarballs match the pinned Debian source control file. This comparison does not establish runtime relinkability.

## macOS arm64

All 41 source downloads pinned by checksum matched the receipts. For x264, the upstream archive directory identified revision b35605ace3ddf7c1a5d67a2eb553f034aef41d55. Its local hash is recorded separately because the receipt provides no archive hash. The build log shows matching bottle installation lines for 27 of 42 formulae. The other 15 lack this evidence. Bottle names alone cannot prove exact binary provenance.

The ZIP's native/libraries.json covers 50 libraries from 42 formulae. For 41 formulae the recorded URL and digest or revision appear in the bundled recipe. For libsamplerate 0.2.2 the receipt names the release tar.xz and the recipe names the Git tag archive. Both archives matched their respective SHA-256 values and the nine C and header files directly under src and include matched byte for byte. Retain both and verify build inputs before relying on either. The recipe records lack a tap commit. Verify the exact bottle builds, patches and static dependencies.

Keep rsht-macos-additional-notices.tar.gz and its checksum alongside both Mac downloads. It supplies GLib and libunibreak sources and notices missing from the 40 other formula notice sets.

## Before publication

Reconcile the final inventory against each distributed format, test rebuild instructions and supply the complete corresponding source and required notices alongside the binaries. See [GPLv3 section 6](https://www.gnu.org/licenses/gpl-3.0.html#section6). This review covers native library evidence only. YouTube service permissions remain separate.
