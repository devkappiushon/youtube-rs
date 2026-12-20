%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none
Name:           youtube-rs
Version:        0.5.0~beta.4.playback.5
Release:        1%{?dist}
Summary:        Desktop player for YouTube and YouTube Music
License:        GPL-3.0-only
URL:            https://github.com/manish0467/youtube-rs
Source0:        youtube-rs-linux-x86_64.tar.gz
ExclusiveArch:  x86_64
Requires:       libxkbcommon-x11.so.0()(64bit)
Requires:       (libayatana-appindicator3.so.1()(64bit) or libappindicator3.so.1()(64bit))
Requires:       (gstreamer1-plugins-good or gstreamer-plugins-good)
Requires:       desktop-file-utils

%description
A native Rust desktop client for watching videos, browsing Shorts and
listening to music. This package uses the upstream x86_64 release binary.

%prep
echo '53af3360925552cd585c4e9b94d85fa364ae9a103441b62f55e9f3d72f17c25b  %{SOURCE0}' | sha256sum -c -
%setup -q -n youtube-rs-linux-x86_64

%install
install -Dm755 youtube-rs %{buildroot}%{_libexecdir}/youtube-rs/youtube-rs
touch %{buildroot}%{_libexecdir}/youtube-rs/rpm.txt
install -d %{buildroot}%{_bindir}
ln -sr %{buildroot}%{_libexecdir}/youtube-rs/youtube-rs %{buildroot}%{_bindir}/youtube-rs
install -Dm644 youtube-rs.desktop %{buildroot}%{_datadir}/applications/youtube-rs.desktop
install -Dm644 youtube-rs.png %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/youtube-rs.png
install -Dm644 com.manish0467.youtube-rs.metainfo.xml %{buildroot}%{_datadir}/metainfo/com.manish0467.youtube-rs.metainfo.xml

%files
%license LICENSE
%doc THIRD_PARTY.md THIRD_PARTY.txt
%{_libexecdir}/youtube-rs/
%{_bindir}/youtube-rs
%{_datadir}/applications/youtube-rs.desktop
%{_datadir}/icons/hicolor/256x256/apps/youtube-rs.png
%{_datadir}/metainfo/com.manish0467.youtube-rs.metainfo.xml
