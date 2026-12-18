#!/usr/bin/env bash
# Build only for the host. No release uploads, tags, or signing credentials.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release
python3 packaging/notices.py
bash packaging/linux/make-tar.sh
version=$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml","rb"))["package"]["version"])')
out="dist/$version/linux"
mkdir -p "$out"
mv youtube-rs-linux-x86_64.tar.gz "$out/"
(cd "$out" && sha256sum youtube-rs-linux-x86_64.tar.gz > SHA256SUMS.txt)
echo "Local package and checksum in $out"
