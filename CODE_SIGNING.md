# Release verification

The youtube-rs release workflow produces unsigned Windows packages and ad hoc signed macOS bundles. Apple has not notarized these builds. No third-party signing sponsorship is claimed. An operating system may warn about an unknown publisher or block a launch.

[Release downloads](https://github.com/manish0467/youtube-rs/releases) include a SHA-256 manifest. A matching hash detects corruption. Anyone able to replace both the package and the manifest could also change that hash.

For public repositories, the workflow requests [GitHub build attestations](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations) for each file. The private workflow skips this step. A maintainer can optionally sign a local manifest using an existing GPG key. Verify the key fingerprint through a separate trusted channel.

See [installation and verification](docs/distribution.md) and [privacy](PRIVACY.md).
