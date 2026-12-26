#!/usr/bin/env bash
# Run from the checkout root. The archive keeps these files beside the manifest.
set -euo pipefail
dest=${1:?destination required}
mkdir -p "$dest"
while read -r digest url; do
  name=${url##*/}
  if [[ $url == https://codeload.github.com/* ]]; then
    name="$name.tar.gz"
  fi
  file="$dest/$name"
  if [[ ! -f $file ]]; then
    curl -fsSL --retry 3 --proto '=https' "$url" -o "$file"
  fi
  printf '%s  %s\n' "$digest" "$file" | sha256sum --check -
done < packaging/native/sources.sha256
