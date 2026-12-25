#!/usr/bin/env bash
# Build both package formats from the exact same tarball as the release job.
set -euo pipefail
tag=${1:?expected release tag}
[[ $tag =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-(beta|rc)\.[0-9]+(\.playback\.[0-9]+)?)?$ ]] || exit 2
version=${tag#v}
tarball=youtube-rs-linux-x86_64.tar.gz
hash=$(sha256sum "$tarball" | cut -d' ' -f1)
recipes=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/arch"
sed -E "s/^pkgver=.*/pkgver=${version//-/}/; s/^_tag=.*/_tag=$tag/; s/^sha256sums=.*/sha256sums=('$hash')/" \
  "$recipes/aur/PKGBUILD" > "$work/arch/PKGBUILD"
cp "$tarball" "$work/arch/youtube-rs-$tag.tar.gz"
if command -v makepkg >/dev/null; then
  (cd "$work/arch" && makepkg --nodeps --clean --noconfirm)
else
  docker run --rm -e "BUILD_UID=$(id -u)" -v "$work/arch:/build" -w /build archlinux:base-devel \
    bash -ec 'useradd -m -u "$BUILD_UID" builder; runuser -u builder -- makepkg --nodeps --clean --noconfirm'
fi
cp "$work/arch/youtube-rs-bin-${version//-/}-1-x86_64.pkg.tar.zst" .
sed -E "s/^Version:.*/Version: ${version//-/\~}/; s/^Release:.*/Release: 1/; s/[a-f0-9]{64}/$hash/" \
  "$recipes/rpm/youtube-rs.spec" > "$work/youtube-rs.spec"
rpmbuild -bb --define "_tmppath $work" --define "_dbpath $work/db" --define "_topdir $work/rpm" --define "_sourcedir $PWD" \
  --define "_libexecdir /usr/libexec" "$work/youtube-rs.spec"
cp "$work/rpm/RPMS/x86_64/"*.rpm "youtube-rs-${version//-/.}-1.x86_64.rpm"
