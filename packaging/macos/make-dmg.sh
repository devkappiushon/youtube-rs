#!/usr/bin/env bash
# Package target/release/youtube-rs into YouTube.app (with bundled libmpv Frameworks)
# and create a drag-to-Applications compressed .dmg + .zip.
set -euo pipefail

VERSION="${1:?Pass the Cargo package version}"
OUT_DIR="dist"
APP="$OUT_DIR/YouTube.app"
DMG_STAGE="$OUT_DIR/dmg-stage"

rm -rf "$APP" "$DMG_STAGE"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Frameworks" "$APP/Contents/Resources"

cp target/release/youtube-rs "$APP/Contents/MacOS/youtube-rs"

cp LICENSE THIRD_PARTY.md dist/THIRD_PARTY.txt "$APP/Contents/Resources/"

# Generate icon.icns from assets/icon/icon-macos.png using sips + iconutil
if [ -f assets/icon/icon-macos.png ]; then
  ICONSET="$OUT_DIR/icon.iconset"
  rm -rf "$ICONSET" && mkdir -p "$ICONSET"
  for sz in 16 32 128 256 512; do
    sips -z $sz $sz assets/icon/icon-macos.png --out "$ICONSET/icon_${sz}x${sz}.png" >/dev/null
    sz2=$((sz * 2))
    sips -z $sz2 $sz2 assets/icon/icon-macos.png --out "$ICONSET/icon_${sz}x${sz}@2x.png" >/dev/null
  done
  iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/icon.icns"
  rm -rf "$ICONSET"
fi

cat > "$APP/Contents/Info.plist" << EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Rsht</string>
  <key>CFBundleDisplayName</key><string>Rsht</string>
  <key>CFBundleIdentifier</key><string>com.manish0467.youtube-rs</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleExecutable</key><string>youtube-rs</string>
  <key>CFBundleIconFile</key><string>icon.icns</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
EOF

# Bundle libmpv + all transitive Homebrew dylibs into Contents/Frameworks
dylibbundler -od -b \
  -x "$APP/Contents/MacOS/youtube-rs" \
  -d "$APP/Contents/Frameworks" \
  -p "@executable_path/../Frameworks/"

python3 packaging/macos/native-notices.py "$APP"

# Sign after rewriting library paths. This provides no Apple publisher identity.
codesign --force --deep --sign - "$APP"
codesign --verify --deep --strict "$APP"

# 1. App bundle ZIP (for Homebrew Cask & direct unzip)
ditto -c -k --sequesterRsrc --keepParent "$APP" youtube-rs-macos-arm64.zip

# 2. Drag-to-Applications DMG
mkdir -p "$DMG_STAGE"
cp -R "$APP" "$DMG_STAGE/"
ln -s /Applications "$DMG_STAGE/Applications"
hdiutil create \
  -volname "Rsht (${VERSION})" \
  -srcfolder "$DMG_STAGE" \
  -ov -format UDZO \
  youtube-rs-macos-arm64.dmg
