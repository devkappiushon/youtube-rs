#!/usr/bin/env bash
set -euo pipefail
[[ "$(uname -sm)" == "Linux x86_64" ]] || { echo "Expected Linux x86_64" >&2; exit 1; }
name=youtube-rs-linux-x86_64
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir "$stage/$name"
install -m755 target/release/youtube-rs "$stage/$name/"
install -m644 packaging/linux/{youtube-rs.desktop,com.manish0467.youtube-rs.metainfo.xml} \
    LICENSE THIRD_PARTY.md dist/THIRD_PARTY.txt "$stage/$name/"
mkdir "$stage/$name/docs"
install -m644 CHANGELOG.md KNOWN_ISSUES.md SECURITY.md CODE_SIGNING.md PRIVACY.md README.md "$stage/$name/"
install -m644 docs/distribution.md docs/beta-4-tests.md docs/releasing.md "$stage/$name/docs/"
install -m644 assets/icon/icon.png "$stage/$name/youtube-rs.png"
tar -C "$stage" -czf "$name.tar.gz" "$name"
