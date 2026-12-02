# SPDX-License-Identifier: GPL-3.0-or-later
# openSUSE Tumbleweed (D-029). `scripts/package/opensuse.sh` defines `pkg_version`.

# Cargo strips the debug information, so there is no debuginfo package.
%global debug_package %{nil}

Name:           telegraph
Version:        %{pkg_version}
Release:        1
Summary:        Unofficial Telegram client for GNOME
License:        GPL-3.0-or-later AND BSL-1.0
Group:          Productivity/Networking/Instant Messenger
URL:            https://github.com/MedaiP90/Telegraph
Source0:        telegraph.tar.gz

BuildRequires:  AppStream
BuildRequires:  cargo
BuildRequires:  desktop-file-utils
BuildRequires:  gcc
BuildRequires:  gcc-c++
BuildRequires:  gettext-tools
BuildRequires:  glib2-devel
BuildRequires:  gtk4-devel >= 4.20
BuildRequires:  libadwaita-devel >= 1.8
BuildRequires:  libc++-devel
BuildRequires:  libc++abi-devel
BuildRequires:  meson

Requires:       libadwaita-1-0 >= 1.8
Requires:       libc++1
Requires:       libc++abi1
Requires:       libgtk-4-1 >= 4.20

%description
Telegraph is an unofficial Telegram client for GNOME. It uses the Telegram
API. It works on desktop screens and on mobile screens. Telegraph is an
independent project. Telegram does not make or approve it.

%prep
%autosetup -n telegraph

%build
meson setup _build --prefix=/usr --buildtype=release -Dprofile=default
meson compile -C _build

%check
meson test -C _build --print-errorlogs

%install
DESTDIR=%{buildroot} meson install -C _build --no-rebuild
%find_lang %{name}

%files -f %{name}.lang
%dir %{_datadir}/licenses/%{name}
%license %{_datadir}/licenses/%{name}/LICENSE.tdlib
%{_bindir}/telegraph
%{_datadir}/telegraph/
%{_datadir}/applications/io.github.MedaiP90.Telegraph.desktop
%{_datadir}/dbus-1/services/io.github.MedaiP90.Telegraph.service
%{_datadir}/metainfo/io.github.MedaiP90.Telegraph.metainfo.xml
%{_datadir}/glib-2.0/schemas/io.github.MedaiP90.Telegraph.gschema.xml
%dir %{_datadir}/icons/hicolor
%dir %{_datadir}/icons/hicolor/scalable
%dir %{_datadir}/icons/hicolor/scalable/apps
%dir %{_datadir}/icons/hicolor/symbolic
%dir %{_datadir}/icons/hicolor/symbolic/apps
%{_datadir}/icons/hicolor/scalable/apps/io.github.MedaiP90.Telegraph.svg
%{_datadir}/icons/hicolor/symbolic/apps/io.github.MedaiP90.Telegraph-symbolic.svg
