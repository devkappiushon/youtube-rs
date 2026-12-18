#!/usr/bin/env bash
# Build youtube-rs-linux-x86_64.AppImage bundling youtube-rs + libmpv.so + desktop metadata.
set -euo pipefail

APPDIR="dist/AppDir"
rm -rf "$APPDIR"
mkdir -p \
  "$APPDIR/usr/bin" \
  "$APPDIR/usr/lib" \
  "$APPDIR/usr/share/applications" \
  "$APPDIR/usr/share/icons/hicolor/256x256/apps" \
  "$APPDIR/usr/share/metainfo"

mkdir -p "$APPDIR/usr/share/doc/youtube-rs"
install -m644 LICENSE THIRD_PARTY.md dist/THIRD_PARTY.txt "$APPDIR/usr/share/doc/youtube-rs/"
touch "$APPDIR/usr/bin/appimage.txt"
install -m 0755 target/release/youtube-rs "$APPDIR/usr/bin/youtube-rs"
install -m 0644 packaging/linux/youtube-rs.desktop "$APPDIR/youtube-rs.desktop"
install -m 0644 packaging/linux/youtube-rs.desktop "$APPDIR/usr/share/applications/youtube-rs.desktop"
install -m 0644 assets/icon/icon.png "$APPDIR/youtube-rs.png"
install -m 0644 assets/icon/icon.png "$APPDIR/usr/share/icons/hicolor/256x256/apps/youtube-rs.png"
install -m 0644 packaging/linux/com.manish0467.youtube-rs.metainfo.xml "$APPDIR/usr/share/metainfo/com.manish0467.youtube-rs.metainfo.xml"

# Bundle libmpv.so* so the AppImage runs on distros without system libmpv installed
for lib in /usr/lib/x86_64-linux-gnu/libmpv.so* /usr/lib/libmpv.so*; do
  if [ -e "$lib" ]; then cp -a "$lib" "$APPDIR/usr/lib/"; fi
done
test -s "$APPDIR/usr/lib/libmpv.so.2"

cat > "$APPDIR/AppRun" << 'EOF'
#!/usr/bin/env bash
HERE="$(dirname "$(readlink -f "$0")")"
export LD_LIBRARY_PATH="${HERE}/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec "${HERE}/usr/bin/youtube-rs" "$@"
EOF
chmod +x "$APPDIR/AppRun"

TOOL="dist/appimagetool-x86_64.AppImage"
if [ ! -x "$TOOL" ]; then
  curl -fsSL "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage" -o "$TOOL"
  chmod +x "$TOOL"
fi

# Review new continuous releases before allowing them to execute.
echo "e8c1169c4af66c3184d7ee110713d4be04befe671fa358e2c1591ee840553b03  $TOOL" | sha256sum --check -
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$TOOL" "$APPDIR" youtube-rs-linux-x86_64.AppImage
