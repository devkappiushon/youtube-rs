# Rsht trailer

The original is a 35-second illustrated feature tour. The crab comes from site/public/mark.svg. The windows, sample titles and landscapes are illustrations, not recordings. No user account, live service or third-party video is used.

## Render

Use a Linux desktop with Node.js, npm, Chromium, FFmpeg and Bash. From this folder run the following commands.

```sh
npm ci
bash render.sh
```

Set CHROME to the browser executable if it differs from /usr/bin/chromium. Pass one or more composition names to render a subset, for example `bash render.sh Vertical Square`. The first run requires internet access for npm.

The finished files in out/ are Rsht-Wide.mp4 (1920 × 1080), Rsht-Vertical.mp4 (1080 × 1920) and Rsht-Square.mp4 (1080 × 1080). Each is H.264 at 24 fps with stereo AAC. Files without the Rsht prefix are silent intermediates.

## Customize

- Edit times, titlesBig and sub in scenes.jsx for the chapter timing and headlines. Times are in seconds. For a different total length, update the composition duration, progress bar and audio filter too.
- Change the palettes in Vista, sample titles in titles, and the destination on the end card. Replace public/mark.svg to update the icon. The Inter license is beside the fonts.
- pulse.wav is the original instrumental from Sound. mix.sh trims the long silent tail and adjusts tempo to fit. To remix without re-rendering, run `bash mix.sh Wide Vertical Square`. For silent exports, remove pulse.wav from this directory before mixing.
- Verify the repository URL and release status before publishing. Nothing here posts online.

## 30-second beta trailer

The hybrid edit combines the animation with full-frame excerpts from the original silent beta recording in `../site/public/demo.mp4`. It uses the same original instrumental. From this folder, after installing the dependencies, run

```sh
bash hybrid.sh
bash web-hybrid.sh
```

The first script makes wide, square and vertical masters in `out/Rsht-Hybrid*.mp4`. It also creates intermediate frames under `out/hybrid/`. Keep those frames local. The second updates the two website videos and posters. Match site/public/trailer.vtt and the chapter buttons to the cuts in scenes.jsx when changing the timing.

The original illustrated version is still available through render.sh. The hybrid version shows a previous beta, including third-party thumbnails and a playing Short. Review media rights and the visible feed before public distribution.
