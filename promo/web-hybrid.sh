#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [ $# = 0 ]; then set -- Wide Square; fi
for name in "$@"; do
  case "$name" in
    Wide) poster=trailer.jpg ;;
    Square) poster=trailer-square.jpg ;;
    *) exit 1 ;;
  esac
  ffmpeg -loglevel error -y -i "out/Rsht-Hybrid$name.mp4" -vf scale=-2:900:flags=lanczos -c:v libx264 -threads 3 -crf 20 -preset fast -pix_fmt yuv420p -c:a copy -movflags +faststart "out/web-$name.mp4"
  ffmpeg -loglevel error -y -ss 3.75 -i "out/web-$name.mp4" -frames:v 1 -q:v 2 "out/$poster"
  cp "out/web-$name.mp4" "../site/public/rsht-$name.mp4"
  cp "out/$poster" "../site/public/$poster"
done
