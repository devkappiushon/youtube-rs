# Download and install youtube-rs

Choose a file from the [releases page](https://github.com/manish0467/youtube-rs/releases). Private releases are visible only to accounts with repository access. If you see a 404, check that you are signed into the right account.

| Computer | File | Install or upgrade |
| --- | --- | --- |
| Windows x64 | `youtube-rs-setup-x86_64.exe` | Close the app and run the installer. Use the existing installation folder. |
| Windows x64 portable | `youtube-rs-windows-x86_64.zip` | Extract to a writable folder. Keep the DLL and portable.txt beside the executable. Back up the data folder before upgrading. |
| Apple silicon | `youtube-rs-macos-arm64.dmg` or `.zip` | Quit the app and copy YouTube.app into Applications. Both formats contain the same app. |
| Ubuntu or Debian x64 | `youtube-rs-linux-x86_64.deb` | Run `sudo apt install ./youtube-rs-linux-x86_64.deb` from the download folder. |
| Linux x64 | `youtube-rs-linux-x86_64.AppImage` | Run `chmod +x youtube-rs-linux-x86_64.AppImage`, then open the file. |
| Linux x64 with libmpv | `youtube-rs-linux-x86_64.tar.gz` | Extract with `tar -xzf youtube-rs-linux-x86_64.tar.gz` and run the binary inside. |

Use Windows Installed apps to remove an installed copy, or `sudo apt remove youtube-rs` for the Debian package. For the other formats, remove the extracted app or AppImage. Keep personal data and downloads until you are sure you no longer need them.

## Check your download

Compare the full result with the matching filename in SHA256SUMS.txt from the same release. Substitute the actual filename as needed.

- Windows PowerShell — `Get-FileHash .\youtube-rs-setup-x86_64.exe -Algorithm SHA256`
- macOS — `shasum -a 256 youtube-rs-macos-arm64.dmg`
- Linux — `sha256sum youtube-rs-linux-x86_64.tar.gz`

If the values differ, discard the download. For a public release with attestations, use `gh attestation verify FILENAME --repo manish0467/youtube-rs` to check its GitHub origin. For a separately signed manifest use `gpg --verify SHA256SUMS.txt.asc SHA256SUMS.txt` with the verified maintainer key. See [signing status](../CODE_SIGNING.md).

## Troubleshooting

- **Unknown publisher or blocked launch** — Windows builds are unsigned and Apple has not notarized the macOS app. Leave system protections enabled. If you cannot verify the download, use the [source build instructions](../README.md#building-from-source).
- **Linux startup failure** — Start the binary from a terminal and look for missing shared libraries. If FUSE is unavailable, use the tarball or Debian package. Packages built on newer distributions may require newer system libraries.
- **Black video or high CPU usage** — Toggle hardware video decoding in playback settings and reopen the video.
- **Repeated buffering** — Try Auto quality, then Data saver on a limited connection. Check whether playback works with another video.
- **Missing update** — Get the latest compatible package manually. Earlier beta builds may search for older filenames.

For other problems, [file a bug report](https://github.com/manish0467/youtube-rs/issues/new?template=bug_report.yml). Include the build version, installation format and exact steps. Remove emails, cookies, tokens, private URLs and personal paths from logs and screenshots.
