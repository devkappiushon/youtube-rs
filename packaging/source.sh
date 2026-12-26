#!/usr/bin/env bash
# Archive the tagged desktop sources and the exact locked Cargo dependencies.
set -euo pipefail
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
root="$work/rsht-source"
mkdir -p "$root/.cargo"
git archive HEAD -- Cargo.toml Cargo.lock build.rs src tests assets locales vendor site/badge \
    packaging installer linux macos .github/workflows flake.nix flake.lock \
    LICENSE NOTICE THIRD_PARTY.md TRADEMARK.md README.md CHANGELOG.md docs/releasing.md \
    | tar -xf - -C "$root"
git rev-parse HEAD > "$root/REVISION"
(
    cd "$root"
    cargo vendor --locked --versioned-dirs crates > .cargo/config.toml
    test -s .cargo/config.toml
    CARGO_HOME="$work/empty" cargo metadata --locked --offline --format-version 1 >/dev/null
)
bash packaging/native-sources.sh "$root/native-sources"
mkdir -p dist
tar -C "$work" -czf dist/rsht-source.tar.gz rsht-source
