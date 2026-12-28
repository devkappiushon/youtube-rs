#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
mkdir -p out
if [ $# = 0 ]; then set -- Wide Vertical Square; fi
for key in "$@"; do
  node_modules/.bin/remotion render scenes.jsx "$key" "out/$key.mp4" --browser-executable="${CHROME:-/usr/bin/chromium}" --concurrency=${JOBS:-2} --disable-parallel-encoding --crf=16 --overwrite >"out/$key.log" 2>&1 || { tail -20 "out/$key.log"; exit 1; }
done
bash mix.sh "$@"
