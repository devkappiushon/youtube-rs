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

A pushed version tag or manual release dispatch runs checks, audits the lockfile and builds all three platforms. The tag must equal the Cargo version prefixed with v. Manual runs default to build-only. Pushing a version tag or clearing the build-only checkbox creates a **draft** after checks pass. Review the exact commit, all downloads, native source and notice coverage, upgrade results and prerelease flag in GitHub Releases before manually publishing. Never publish an incomplete draft after a failed upload. The Linux job runs `packaging/linux/make-extra.sh` on the release tarball to generate Arch and RPM packages. It updates temporary recipe copies with the tag and computed checksum. The recipes in the source tree remain pinned to beta.5. The draft job requires all nine packages and rsht-source.tar.gz, generates one SHA256SUMS.txt and verifies it before publication. No package registry or mailing list is updated by the workflow. Tags with a hyphen create prereleases. A private release remains restricted to repository readers. The workflow retains intermediate artifacts for one day.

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

The Windows SDK, Linux appimagetool and AppImage runtime checksums are pinned. If a download changes, review the upstream release, compare its published digest, then update the pinned filename and SHA-256 together. Never skip the check. AppImage's continuous download can change without a URL change. Use a freshly downloaded copy after updating the pin.

## Upgrade check for the next beta

1. Start with a disposable profile on the published `v0.5.0-beta.4.playback.5` package. Record the installation path, settings, library and a test download. Keep a backup.
2. Run `cargo test --locked update::tests` to check feed selection and package names. These tests simulate releases. Record actual installation results separately for each OS and package.
3. Playback.5 skips normal checks. Test a manual upgrade using the [same package format](distribution.md). Check the checksum first.
4. Relaunch, verify the version and saved data, and check startup entries. On a publicly readable feed, confirm that the new build reports no further update for the same version. With a newer candidate, record the offered tag and filename. Verify that disabling automatic checks persists after restarting. Verify removal instructions against the installed package. Test rollback with the backup on the disposable profile.
5. In the release notes, list changes, tested upgrade paths, manual steps and outstanding [known issues](../KNOWN_ISSUES.md). Include the matching source revision, third-party notices, checksums and signing status. Keep the prior release available.

Use the scripts under `packaging/` for current builds. The top-level `linux/` and `installer/` directories contain legacy upstream packaging for ytm-rs.

## Desktop source bundle

From the clean release commit, run `bash packaging/source.sh` on Linux. This archives desktop code, vendored patches, build inputs, packaging scripts and the revision from HEAD. It also fetches and verifies the pinned files in [the native manifest](../packaging/native/sources.sha256). Update the manifest after reviewing any change to Ubuntu mpv or the pinned binaries. Cargo downloads locked crates for all targets. The script checks dependency resolution using an empty Cargo home with networking disabled. This checks resolution only. Rebuild with the native prerequisites on each target and verify the tag, sources and checksums as a recipient.

Keep the archive available beside every binary, including mirrors. Separately supply required native sources, patches, build flags and licenses for the actual bundled libraries. Record those links in each release before distribution. The source archive excludes desktop user data and site recordings. See [notice review](notice-review.md) and [release review](release-review.md).

### Candidate checks

The workflow stages the SHA-256-pinned beta.5 packages and compares the candidate payloads on each host. Linux checks tar and DEB contents and Debian version ordering. Windows checks the portable ZIP and runs the per-user installer twice on GitHub-hosted runners. macOS compares bundle names, verifies ZIP signatures and checks the candidate disk image. Keep beta.5 available until the baseline and [checksums](../packaging/beta.5.sha256) are deliberately replaced. These checks do not exercise interactive playback, launcher integration or the live update feed.

For a local Linux check, pass the beta.5 and candidate directories to `python3 packaging/check-upgrade.py`. The candidate directory must contain its tarball, DEB and target/release/youtube-rs. For manual acceptance also launch each older build with an isolated YTM_DATA_DIR, change a setting, close it and launch the new build with the same profile.
