# Rsht 0.5.0 local candidate

Package and launch tests used the local Arch x86_64 candidate before the dependency backports. Rebuild before distribution. Repeat acceptance tests on the exact signed-off commit and downloaded assets before publishing.

| Check | Result |
| --- | --- |
| Desktop | Release binary launched on headless Wayland. Clippy with warnings denied passed. After patching, the debug binary opened offline on headless Wayland. 1,151 tests passed including the GLib regression and 46 were ignored. |
| Services and site | 34 Rust service tests, 12 Python tests and 6 JavaScript tests passed. The smoke crate compiled with zero unit tests. |
| RustSec | Four lockfiles have zero vulnerability-class findings. Three unmaintained warnings remain in the Linux AccessKit dependency tree. See the [patch inventory](../vendor/README.md). |
| Credentials | Gitleaks history scan returned no findings with repository exclusions. Directory scan flagged compiler artifacts, ignored Wrangler data and three source test cases. No confirmed new credential leak. |
| Linux tar | Verified older package checksums. Opened playback.5 and beta.5 separately, set a sidebar preference in each disposable profile, overlaid the candidate and confirmed Rsht opened and retained the setting. |
| DEB, Arch and RPM | Upgraded beta.5 in isolated package roots. Compared installed executables against the build. DEB unpack only, Arch and RPM without dependency resolution or integration scripts. |
| AppImage | Beta.5 could not load Ubuntu FFmpeg libraries on Arch. Extracted candidate launched with its bundled library and again with the incompatible beta library substituted, using the system fallback. FUSE mounting and fresh Ubuntu installs remain untested. |
| GitHub | Release workflow passed actionlint. Manual runs default to build only. Release runs use drafts. No remote run or publication in this pass. |
| Gmail | Both ports negotiated TLS 1.3 with SMTP authentication advertised. The maintainer confirmed receipt of the beta self-test in the intended Gmail inbox. Reply routing remains unchecked. The self-test did not read the subscriber list. |

Still required before stable release are native Windows and macOS checks, clean-system installs, live playback, real updater and rollback checks, [native source verification](notice-review.md), and [service permission review](release-review.md). Keep public promotion on hold.
