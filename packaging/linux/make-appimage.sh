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
install -m644 packaging/native/appimage/LICENSE "$APPDIR/usr/share/doc/youtube-rs/appimage-runtime-LICENSE"
cp -R packaging/native/appimage "$APPDIR/usr/share/doc/youtube-rs/runtime"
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
if [[ ${GITHUB_ACTIONS:-} == true ]]; then
  version=$(dpkg-query -W -f='${source:Version}' libmpv2)
  grep -Fq "/mpv_${version}.dsc" packaging/native/sources.sha256 || {
    echo "Review Ubuntu mpv $version and update the source manifest." >&2
    exit 1
  }
  test -s /usr/share/doc/libmpv2/copyright
fi
if [[ -f /usr/share/doc/libmpv2/copyright ]]; then
  cp /usr/share/doc/libmpv2/copyright "$APPDIR/usr/share/doc/youtube-rs/mpv-copyright"
  dpkg-query -W -f='${source:Package} ${source:Version}\n' libmpv2 > "$APPDIR/usr/share/doc/youtube-rs/mpv-source.txt"
fi

cat > "$APPDIR/AppRun" << 'EOF'
#!/usr/bin/env bash
HERE="$(dirname "$(readlink -f "$0")")"
# Ubuntu's libmpv can require older FFmpeg sonames than the host provides.
if command -v ldd >/dev/null && LC_ALL=C ldd "$HERE/usr/lib/libmpv.so.2" 2>&1 | grep -q 'not found'; then
  echo "Bundled libmpv dependencies unavailable. Trying system libmpv.so.2." >&2
else
  export LD_LIBRARY_PATH="${HERE}/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi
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
RUNTIME="dist/runtime-x86_64"
if [ ! -f "$RUNTIME" ]; then
  curl -fsSL "https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64" -o "$RUNTIME"
fi
echo "617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46  $RUNTIME" | sha256sum --check -
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$TOOL" --runtime-file "$RUNTIME" "$APPDIR" youtube-rs-linux-x86_64.AppImage
