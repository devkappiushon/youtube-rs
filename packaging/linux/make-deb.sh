#!/usr/bin/env bash
# Build youtube-rs-linux-x86_64.deb from target/release/youtube-rs.
set -euo pipefail

RAW_VER="${1:?Pass the Cargo package version}"
# Debian versions use ~ for pre-release suffixes (0.5.0~beta.1)
DEB_VER="${RAW_VER//-/\~}"
PKG="dist/deb-root"

rm -rf "$PKG"
mkdir -p \
  "$PKG/DEBIAN" \
  "$PKG/usr/bin" \
  "$PKG/usr/share/applications" \
  "$PKG/usr/share/icons/hicolor/256x256/apps" \
  "$PKG/usr/share/metainfo"

mkdir -p "$PKG/usr/share/youtube-rs"
touch "$PKG/usr/share/youtube-rs/deb.txt"
install -m 0755 target/release/youtube-rs "$PKG/usr/bin/youtube-rs"
install -m 0644 packaging/linux/youtube-rs.desktop "$PKG/usr/share/applications/youtube-rs.desktop"
install -m 0644 assets/icon/icon.png "$PKG/usr/share/icons/hicolor/256x256/apps/youtube-rs.png"
install -m 0644 packaging/linux/com.manish0467.youtube-rs.metainfo.xml "$PKG/usr/share/metainfo/com.manish0467.youtube-rs.metainfo.xml"

mkdir -p "$PKG/usr/share/doc/youtube-rs"
install -m644 LICENSE "$PKG/usr/share/doc/youtube-rs/copyright"
install -m644 THIRD_PARTY.md dist/THIRD_PARTY.txt "$PKG/usr/share/doc/youtube-rs/"
INSTALLED_KB=$(du -sk "$PKG/usr" | awk '{print $1}')

cat > "$PKG/DEBIAN/control" << EOF
Package: youtube-rs
Version: ${DEB_VER}
Section: video
Priority: optional
Architecture: amd64
Installed-Size: ${INSTALLED_KB}
Maintainer: manish0467 <manish0467@users.noreply.github.com>
Depends: libmpv2, libgtk-3-0t64 | libgtk-3-0, libwebkit2gtk-4.1-0, libasound2t64 | libasound2, libdbus-1-3
Recommends: ffmpeg
Homepage: https://github.com/manish0467/youtube-rs
Description: Native Rust desktop client for YouTube and YouTube Music
 Fast native desktop client for YouTube and YouTube Music powered by egui and libmpv,
 featuring 4K60 playback, Shorts, Live Chat, SponsorBlock, offline downloads, and PiP.
EOF

dpkg-deb --root-owner-group --build "$PKG" youtube-rs-linux-x86_64.deb
