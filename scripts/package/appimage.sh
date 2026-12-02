#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Build `Telegraph-<version>-x86_64.AppImage` and its zsync file on Ubuntu 24.04.
# Usage: scripts/package/appimage.sh <version>
source "$(dirname "$0")/common.sh"
source "$repo_root/build-aux/appimage/sources.sh"
source "$repo_root/build-aux/appimage/build-gtk-stack.sh"

version=${1:?usage: $0 <version>}
# The file name keeps the semver form. This call only validates it.
map_version deb "$version" >/dev/null
require_environment

app_id=io.github.MedaiP90.Telegraph
app_dir=$work_dir/AppDir
tools_dir=$work_dir/tools
update_information='gh-releases-zsync|MedaiP90|Telegraph|latest|Telegraph-*x86_64.AppImage.zsync'

install_dependencies() {
    install_build_dependencies
    build_gtk_stack
    install_rustup
}

# Meson of the GTK stack step.
export PATH="$meson_dir/bin:$PATH"
provision
prepare_source

meson setup "$work_dir/build" "$source_dir" --prefix=/usr --buildtype=release -Dprofile=default
meson compile -C "$work_dir/build"
meson test -C "$work_dir/build" --print-errorlogs
meson install -C "$work_dir/build" --no-rebuild --destdir "$app_dir"

# D-Bus activation needs a fixed binary path. The AppImage has none.
sed -i '/^DBusActivatable=/d' "$app_dir/usr/share/applications/$app_id.desktop"
rm -r "$app_dir/usr/share/dbus-1/services"

mkdir -p "$tools_dir"
fetch "$linuxdeploy_url" "$linuxdeploy_sha256" "$tools_dir/linuxdeploy"
fetch "$plugin_gtk_url" "$plugin_gtk_sha256" "$tools_dir/linuxdeploy-plugin-gtk.sh"
fetch "$plugin_appimage_url" "$plugin_appimage_sha256" "$tools_dir/linuxdeploy-plugin-appimage"
fetch "$runtime_url" "$runtime_sha256" "$tools_dir/runtime"
chmod +x "$tools_dir"/linuxdeploy*
export PATH="$tools_dir:$PATH"
# Containers have no FUSE.
export APPIMAGE_EXTRACT_AND_RUN=1

DEPLOY_GTK_VERSION=4 linuxdeploy --appdir "$app_dir" \
    --executable "$app_dir/usr/bin/telegraph" \
    --desktop-file "$app_dir/usr/share/applications/$app_id.desktop" \
    --icon-file "$app_dir/usr/share/icons/hicolor/scalable/apps/$app_id.svg" \
    --plugin gtk

# GTK 4.20 needs Wayland 1.24. Older hosts do not have it, and linuxdeploy never bundles it.
cp -L /usr/lib/x86_64-linux-gnu/libwayland-client.so.0 "$app_dir/usr/lib/"

# The plugin forces a theme and X11. Both break libadwaita on Wayland.
sed -i '/GTK_THEME=\|GDK_BACKEND=/d' "$app_dir/apprun-hooks/linuxdeploy-plugin-gtk.sh"
cp "$repo_root/build-aux/appimage/telegraph-hook.sh" "$app_dir/apprun-hooks/"
sed -i 's|^exec |source "$this_dir"/apprun-hooks/"telegraph-hook.sh"\nexec |' "$app_dir/AppRun"

# One schema folder for the app, GTK, and the desktop settings.
cp /usr/share/glib-2.0/schemas/*.xml "$app_dir/usr/share/glib-2.0/schemas/"
glib-compile-schemas "$app_dir/usr/share/glib-2.0/schemas"
# Hosts without GNOME have no Adwaita icons.
cp -r /usr/share/icons/Adwaita "$app_dir/usr/share/icons/"

license_dir=$app_dir/usr/share/licenses/telegraph
cp /usr/share/doc/libc++1-18/copyright "$license_dir/LICENSE.libcxx"
cp -r "$stack_licenses_dir"/. "$license_dir/"

output=Telegraph-$version-x86_64.AppImage
cd "$work_dir"
LDAI_OUTPUT=$output \
    LDAI_UPDATE_INFORMATION=$update_information \
    LDAI_RUNTIME_FILE=$tools_dir/runtime \
    linuxdeploy-plugin-appimage --appdir "$app_dir"

publish "$work_dir/$output" "$work_dir/$output.zsync"
