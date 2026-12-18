# Preparing a release without paid services

## Local Linux build

On Linux x86_64, install the [build prerequisites](../README.md#building-from-source), Python 3.11 or later, tar and coreutils. Run from the repository root.

```sh
bash packaging/local-linux.sh
```

The archive and checksum appear under `dist/<version>/linux/`. This uses local CPU and disk. It does not run GitHub Actions, publish files or require a signing service. Build on the oldest Linux distribution you plan to support. Test the exact archive on a clean machine.

If you already have a GPG signing key, change to the output directory and run `gpg --armor --detach-sign SHA256SUMS.txt`. Share the .asc file and the public key fingerprint separately. Keep the secret key offline and out of the repository.

## Before distribution

1. Review the version in Cargo.toml and Cargo.lock, the changelog, privacy policy and third-party notices. Check entries with missing license files and keep matching sources for bundled components.
2. Run `cargo audit`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked`. Review warnings, including indirect dependencies.
3. Check clean install, upgrade from the previous beta and removal. Verify settings and downloads survive upgrades. Try sign-in, playback, Shorts, interrupted connections and quitting during preloading.
4. Keep a copy of the last working release. If an update breaks playback, stop distributing it and publish a corrected build with a higher version. Avoid replacing an already distributed file under the same tag.

## Optional GitHub release

On a private repository, hosted builds use the account's included minutes and storage. Review [GitHub billing limits](https://docs.github.com/en/billing/how-tos/set-up-budgets) before pushing. A notification alone does not stop spending. Use a blocking budget where available, or keep builds local. Main branch pushes and pull requests also run CI.

A pushed version tag or manual release dispatch runs checks, audits the lockfile and builds all three platforms. The tag must equal the Cargo version prefixed with v. A successful workflow publishes automatically. Tags with a hyphen create prereleases. A private release remains restricted to repository readers. The workflow retains intermediate artifacts for one day.

## Building on your own Windows or Mac computer

Run these commands from the repository root on the matching computer. Each uses the same packaging scripts as CI. Stop if any command fails.

### Windows x64

Use PowerShell 7 with Rust MSVC, Visual Studio C++ build tools, Python, 7-Zip, NASM and NSIS. The SDK script downloads the pinned libmpv archive, verifies its SHA-256 and sets MPV_LIB_DIR for this shell.

```powershell
./packaging/windows/prepare-sdk.ps1
cargo build --release --locked
python packaging/notices.py
./packaging/windows/package.ps1
Get-FileHash youtube-rs-setup-x86_64.exe,youtube-rs-windows-x86_64.zip -Algorithm SHA256
```

### Apple silicon

Use native arm64 Rust, Python 3.11 or later, Xcode command line tools and Homebrew.

```sh
brew install mpv nasm dylibbundler
export MPV_LIB_DIR="$(brew --prefix mpv)/lib"
cargo build --release --locked
python3 packaging/notices.py
version=$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml","rb"))["package"]["version"])')
bash packaging/macos/make-dmg.sh "$version"
shasum -a 256 youtube-rs-macos-arm64.dmg youtube-rs-macos-arm64.zip
```

### Updating packaging tools

The Windows SDK and Linux appimagetool checksums are pinned. If a download changes, review the upstream release, compare its published digest, then update the pinned filename and SHA-256 together. Never skip the check. AppImage's continuous download can change without a URL change. Use a freshly downloaded copy after updating the pin.
