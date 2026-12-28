#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p out/hybrid
cp public/* out/hybrid/
# Keep the entire desktop. Mask the account avatar and soften the private
# cross-device message in place, without trimming the app's right column.
frames() {
  local filters="setpts=(PTS-STARTPTS)*$3,fps=24,delogo=x=1786:y=18:w=74:h=76"
  if [[ $1 == music ]]; then
    filters+="[full];[full]split[desktop][note];[note]crop=756:64:562:772,boxblur=15:3[soft];[desktop][soft]overlay=562:772"
  fi
  ffmpeg -y -loglevel error -ss "$2" -i ../site/public/demo.mp4 -vf "$filters" -frames:v 120 -q:v 2 -start_number 0 "out/hybrid/$1-%03d.jpg"
}
frames feed 0 1
frames mini 24.85 1
frames music 32 1.34
if [ $# = 0 ]; then set -- Wide Square Vertical; fi
for key in "$@"; do
  node_modules/.bin/remotion render scenes.jsx "Hybrid$key" "out/Hybrid$key.mp4" --public-dir=out/hybrid --browser-executable="${CHROME:-/usr/bin/chromium}" --concurrency="${JOBS:-2}" --disable-parallel-encoding --crf=16 --overwrite >"out/Hybrid$key.log" 2>&1 || { tail -c 1000 "out/Hybrid$key.log"; exit 1; }
  ffmpeg -loglevel error -y -i "out/Hybrid$key.mp4" -i pulse.wav -map 0:v -map 1:a -c:v copy -af "atrim=end=27.1,atempo=0.9,volume=2dB,apad,atrim=end=30,afade=t=out:st=28:d=2" -c:a aac -b:a 192k -movflags +faststart "out/Rsht-Hybrid$key.mp4"
done
