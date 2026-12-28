#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
for key in "$@"; do
  if test -f pulse.wav; then
    ffmpeg -loglevel error -y -i "out/$key.mp4" -i pulse.wav -map 0:v -map 1:a -c:v copy -af "atrim=end=27.1,atempo=0.78,volume=2dB,apad,atrim=end=35,afade=t=out:st=33:d=2" -c:a aac -b:a 192k -movflags +faststart "out/Rsht-$key.mp4"
  else
    cp "out/$key.mp4" "out/Rsht-$key.mp4"
  fi
done
