# Changelog

## Unreleased

- Shorts keeps the clip you clicked when recommendations arrive. Scroll over the video to switch clips with comments open, or over comments to read the thread. Stalled Shorts can retry alternate streams.

- Opt in under Settings → Privacy to count your current desktop session on the website. Website visitors can join the beta or release email list.

- Alt+P enters and exits the floating player. Ctrl+B opens the Watch drawer. Ctrl+Shift+Y switches between YouTube and Music.
- The first video waits for the libmpv renderer. Software rendering now uses opaque RGB frames.
- Regular videos can retry a stalled AV1 stream with H.264 or VP9 and refresh the stream from another source. Windows playback still needs confirmation.
- Distribution notices now include project attribution, fonts and embedded JavaScript headers.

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
