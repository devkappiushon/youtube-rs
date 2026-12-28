#!/usr/bin/env bash
# Rebuild the x86-64 runtime with a user-supplied libfuse patch.
set -euo pipefail
image=$(realpath "${1:?original AppImage}")
out=$(realpath -m "${2:?new AppImage}")
sources=$(realpath "${3:?native-sources directory}")
custom=${4:+$(realpath "$4")}
pins=$(realpath "$(dirname "$0")/../native/sources.sha256")
[[ $(uname -m) == x86_64 && ! -e $out && ! -L $out ]]
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
unpack() {
    local digest url file
    read -r digest url < <(grep -F "$1" "$pins")
    file="$sources/${url##*/}"
    [[ $url != https://codeload.github.com/* ]] || file+=.tar.gz
    echo "$digest  $file" | sha256sum -c -
    mkdir "$2"
    tar xf "$file" --strip-components=1 -C "$2"
}
unpack AppImage/type2-runtime runtime
unpack libfuse/libfuse fuse
unpack vasi/squashfuse squashfuse
patch -d fuse -p1 < runtime/patches/libfuse/mount.c.diff
if [[ -n $custom ]]; then patch -d fuse -p1 < "$custom"; fi
prefix=$work/local
CC=cc meson setup build fuse --prefix="$prefix" --libdir=lib --default-library=static \
    -Dutils=false -Dexamples=false -Dtests=false -Duseroot=false -Dinitscriptdir= -Dudevrulesdir="$prefix/udev"
ninja -C build -j4
mkdir -p local/lib local/include/fuse3
cp build/lib/libfuse3.a local/lib/
cp fuse/include/*.h build/libfuse_config.h local/include/fuse3/
(
    cd squashfuse
    ./autogen.sh
    PKG_CONFIG_PATH="$work/build/meson-private" ./configure --disable-shared --without-xz --without-lzo --without-lz4
    make -j4 libsquashfuse.la libsquashfuse_ll.la
)
cc -std=gnu99 -Os -D_FILE_OFFSET_BITS=64 -DGIT_COMMIT='"relinked"' \
    -I. -Isquashfuse -Ilocal/include/fuse3 -Wl,-T,runtime/src/runtime/data_sections.ld \
    runtime/src/runtime/runtime.c -Wl,--start-group squashfuse/.libs/*.a local/lib/libfuse3.a \
    -Wl,--end-group -lzstd -lz -pthread -ldl -o replacement
printf 'AI\002' | dd of=replacement bs=1 seek=8 conv=notrunc status=none
python3 - "$image" "$out" <<'PY'
import shutil, struct, sys
with open(sys.argv[1], "rb") as src:
    header = src.read(64)
    if header[:6] != b"\x7fELF\x02\x01" or header[8:11] != b"AI\x02":
        sys.exit("Expected a 64-bit type 2 AppImage")
    start, = struct.unpack_from("<Q", header, 40)
    size, count = struct.unpack_from("<HH", header, 58)
    src.seek(start + size * count)
    if src.read(4) != b"hsqs":
        sys.exit("No SquashFS at the runtime boundary")
    src.seek(-4, 1)
    with open("replacement", "ab") as target:
        shutil.copyfileobj(src, target)
PY
unset APPIMAGE_EXTRACT_AND_RUN TARGET_APPIMAGE
./replacement --appimage-extract usr/bin/appimage.txt
test -f squashfs-root/usr/bin/appimage.txt
install -m755 replacement "$out"
