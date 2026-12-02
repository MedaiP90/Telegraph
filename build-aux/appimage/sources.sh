# SPDX-License-Identifier: GPL-3.0-or-later
# Pinned downloads of the AppImage build. Source this file.
# To update a version, change the URL and the SHA-256 together.
# shellcheck disable=SC2034  # the build scripts read these variables

gnome_url=https://download.gnome.org/sources
glib_url=$gnome_url/glib/2.86/glib-2.86.4.tar.xz
glib_sha256=d4e2b5d791d5015ffd8c6971ad8e975a0a55c1a14926cdb25cf843ff00682260
pango_url=$gnome_url/pango/1.56/pango-1.56.4.tar.xz
pango_sha256=17065e2fcc5f5a5bdbffc884c956bfc7c451a96e8c4fb2f8ad837c6413cb5a01
gtk_url=$gnome_url/gtk/4.20/gtk-4.20.4.tar.xz
gtk_sha256=a21f825bd44afc4dd99ba4eea8ff57c8f2e51085cb402a68ed4cbb35299826a4
libadwaita_url=$gnome_url/libadwaita/1.8/libadwaita-1.8.8.tar.xz
libadwaita_sha256=9e64939959a071cb660090c0e1b380c51ca29e3cfb57f3f23ea42a9922eb6f41
wayland_url=https://gitlab.freedesktop.org/wayland/wayland/-/releases/1.24.0/downloads/wayland-1.24.0.tar.xz
wayland_sha256=82892487a01ad67b334eca83b54317a7c86a03a89cfadacfef5211f11a5d0536
cairo_url=https://cairographics.org/releases/cairo-1.18.4.tar.xz
cairo_sha256=445ed8208a6e4823de1226a74ca319d3600e83f6369f99b14265006599c32ccb
harfbuzz_url=https://github.com/harfbuzz/harfbuzz/releases/download/10.4.0/harfbuzz-10.4.0.tar.xz
harfbuzz_sha256=480b6d25014169300669aa1fc39fb356c142d5028324ea52b3a27648b9beaad8

# Meson of Ubuntu 24.04 is too old for GTK 4.20.
meson_version=1.8.5
packaging_version=26.4

linuxdeploy_url=https://github.com/linuxdeploy/linuxdeploy/releases/download/1-alpha-20251107-1/linuxdeploy-x86_64.AppImage
linuxdeploy_sha256=c20cd71e3a4e3b80c3483cef793cda3f4e990aca14014d23c544ca3ce1270b4d
plugin_gtk_url=https://raw.githubusercontent.com/linuxdeploy/linuxdeploy-plugin-gtk/7a3fbc31a9e5075073ff8790f26effbac5f84453/linuxdeploy-plugin-gtk.sh
plugin_gtk_sha256=b0f4cbc684a0103a9651f0955b635eaea0096b3a66c0f5a2c2aa337960375171
plugin_appimage_url=https://github.com/linuxdeploy/linuxdeploy-plugin-appimage/releases/download/1-alpha-20250213-1/linuxdeploy-plugin-appimage-x86_64.AppImage
plugin_appimage_sha256=992d502a248e14ab185448ddf6f6e7d25558cb84d4623c354c3af350c25fccb3
runtime_url=https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
runtime_sha256=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d

# Usage: fetch <url> <sha256> <file>
fetch() {
    curl --proto '=https' --tlsv1.2 -fsSL --retry 3 -o "$3" "$1"
    echo "$2  $3" | sha256sum -c --quiet -
}
