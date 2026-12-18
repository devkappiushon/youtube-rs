# Changelog

## 0.5.0-beta.4 · 2026-12-18

- Shorts keeps the channel and title outside the video. Open the full description by clicking the title.
- Shorts can preload up to six clips. Data saver disables preloading and caps automatic quality at 480p.
- The player retries interrupted streams and saves resume positions for up to 250 regular videos.
- Removed Neon account reporting and the online counter. This does not erase data sent by older builds.
- Updated package detection and release filenames. Install this beta manually if an older build reports that it is up to date.
- Updated dependencies and added license inventories and checksums to distribution builds.

### Known limitations

- Windows builds are unsigned. macOS builds are ad hoc signed and have no Apple notarization.
- Private releases require repository access. Automatic update discovery can fail while the repository is private.
- The Linux AppImage still needs compatible system libraries. The Linux tarball also requires a system installation of libmpv.
- Live network recovery, long playback sessions and cross-platform upgrades still need manual verification.

See the [manual beta checklist](docs/beta-4-tests.md) for the checks to run on each package.
