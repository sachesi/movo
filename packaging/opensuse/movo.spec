%define _debugsource_template %{nil}
%define debug_package %{nil}

Name:           movo
# The release workflow sets Version to the tag it builds; OBS counts the Release.
Version:        0.8.2
Release:        0
Summary:        Wayland client for HDRezka

License:        GPL-3.0-only
URL:            https://github.com/sachesi/movo
# Named as the Debian source package names them, which OBS builds from the same files.
Source0:        %{url}/archive/refs/tags/v%{version}.tar.gz#/%{name}_%{version}.orig.tar.gz
# The crates the build needs, from the release, so that it runs without a network.
Source1:        %{url}/releases/download/v%{version}/%{name}-%{version}-vendor.tar.xz#/%{name}_%{version}.orig-vendor.tar.xz

BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  gcc
BuildRequires:  clang-devel
BuildRequires:  cmake
BuildRequires:  desktop-file-utils
BuildRequires:  hicolor-icon-theme
BuildRequires:  pkgconfig(fontconfig)
BuildRequires:  pkgconfig(libpipewire-0.3)
BuildRequires:  pkgconfig(xkbcommon)

Requires:       hicolor-icon-theme
Recommends:     mpv
Recommends:     libvulkan1
Suggests:       meridian-picture-loader

%description
Movo is an unofficial client for the HDRezka streaming site, written in Rust.
It provides a Wayland desktop application built on meridian-toolkit for
browsing catalogs, searching titles, managing favorites and watch history,
and playing streams in its built-in player or an external player such as mpv.

%prep
%autosetup -n %{name}-%{version} -b 1
rm -f rust-toolchain.toml

%build
export CARGO_HOME=$PWD/.cargo-home
export RUSTFLAGS="%{?build_rustflags}"
cargo build --release -p movo --offline --locked

%install
install -Dpm 0755 target/release/movo %{buildroot}%{_bindir}/movo
install -Dpm 0644 crates/movo-desktop/data/io.github.sachesi.Movo.desktop \
  %{buildroot}%{_datadir}/applications/io.github.sachesi.Movo.desktop
install -Dpm 0644 crates/movo-desktop/data/io.github.sachesi.Movo.metainfo.xml \
  %{buildroot}%{_datadir}/metainfo/io.github.sachesi.Movo.metainfo.xml
install -Dpm 0644 crates/movo-desktop/data/icons/hicolor/scalable/apps/io.github.sachesi.Movo.svg \
  %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/io.github.sachesi.Movo.svg
install -Dpm 0644 crates/movo-desktop/data/icons/hicolor/symbolic/apps/io.github.sachesi.Movo-symbolic.svg \
  %{buildroot}%{_datadir}/icons/hicolor/symbolic/apps/io.github.sachesi.Movo-symbolic.svg
install -Dpm 0644 crates/movo-desktop/data/icons/hicolor/512x512/apps/io.github.sachesi.Movo.png \
  %{buildroot}%{_datadir}/icons/hicolor/512x512/apps/io.github.sachesi.Movo.png

%check
desktop-file-validate %{buildroot}%{_datadir}/applications/io.github.sachesi.Movo.desktop
test -x %{buildroot}%{_bindir}/movo

%files
%license LICENSE
%doc README.md
%{_bindir}/movo
%{_datadir}/applications/io.github.sachesi.Movo.desktop
%{_datadir}/metainfo/io.github.sachesi.Movo.metainfo.xml
%{_datadir}/icons/hicolor/scalable/apps/io.github.sachesi.Movo.svg
%{_datadir}/icons/hicolor/symbolic/apps/io.github.sachesi.Movo-symbolic.svg
%{_datadir}/icons/hicolor/512x512/apps/io.github.sachesi.Movo.png

%changelog
