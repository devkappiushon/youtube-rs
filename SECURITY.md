# Report a security issue

Please report a suspected vulnerability privately. Use [GitHub private reporting](https://github.com/manish0467/youtube-rs/security/advisories/new) if the repository offers it. Otherwise arrange a private channel with [the maintainer](https://github.com/manish0467) before sending details. If necessary, ask for a private contact in an issue without disclosing the vulnerability.

Include the affected version, installation type, operating system, expected behavior, impact and the minimum steps to reproduce with a disposable account. Never attach cookies, credentials, access tokens, signed media URLs, private playlists, full logs or a profile folder.

This project is in beta. Recheck on the newest available build when safe. There is no guaranteed response time or backport schedule. Coordinate publication with the maintainer so users have time to update. See [release verification](CODE_SIGNING.md) and [privacy](PRIVACY.md).

## Before making a release public

Fetch the branches and tags you intend to publish. In a full checkout, run Gitleaks locally from the repository root.

```sh
gitleaks git --redact=100 --log-opts="--all HEAD" .
```

Review new and untracked files separately, including screenshots, logs and development session data. This scan only covers local Git history and cannot identify every kind of private data. If you find a real credential, revoke or rotate it before publishing and check where it was shared.

The public repository workflow repeats the scan on main pushes and pull requests. Private repositories skip this job to conserve build minutes. The five original entries in `.gitleaksignore` match specific historical lines containing album identifiers, library request parameters and a WebSocket test example. Review each new finding individually and avoid excluding entire files or rules.
