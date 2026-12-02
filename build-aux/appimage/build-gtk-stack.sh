# SPDX-License-Identifier: GPL-3.0-or-later
# Builds GTK 4.20, libadwaita 1.8, and the newer libraries that they need, because
# Ubuntu 24.04 (the oldest supported glibc) has older versions. Source this file
# after `common.sh` and `sources.sh`.
#
# The libraries replace the distribution libraries in /usr. Use a disposable container only.

# Outside the work folder, so that a builder image keeps them.
meson_dir=/opt/telegraph-meson
stack_licenses_dir=/usr/local/share/telegraph-builder/licenses

install_build_dependencies() {
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq
    apt-get install -y -qq >/dev/null \
        appstream build-essential ca-certificates curl desktop-file-utils file gettext git \
        gir1.2-glib-2.0 libc++-dev libc++abi-dev ninja-build patchelf pkg-config \
        python3-venv sassc xz-utils zsync \
        adwaita-icon-theme gsettings-desktop-schemas \
        libappstream-dev libdrm-dev libegl-dev libepoxy-dev libexpat1-dev libffi-dev libfontconfig-dev \
        libfreetype-dev libfribidi-dev libgdk-pixbuf-2.0-dev libgl-dev libgraphene-1.0-dev \
        libjpeg-dev libmount-dev libpcre2-dev libpixman-1-dev libpng-dev librsvg2-common \
        librsvg2-dev libthai-dev libtiff-dev libx11-dev libx11-xcb-dev libxcb-render0-dev \
        libxcb-shm0-dev libxcb1-dev libxcomposite-dev libxcursor-dev libxdamage-dev \
        libxext-dev libxfixes-dev libxft-dev libxi-dev libxinerama-dev libxkbcommon-dev \
        libxml2-dev libxrandr-dev libxrender-dev wayland-protocols zlib1g-dev

    python3 -m venv "$meson_dir"
    "$meson_dir/bin/pip" install -q "meson==$meson_version" "packaging==$packaging_version"
}

# Usage: build_library <name> <url> <sha256> [meson options...]
build_library() {
    local name=$1 url=$2 sha256=$3 dir=$work_dir/deps/$1
    shift 3
    mkdir -p "$dir"
    fetch "$url" "$sha256" "$dir.tar.xz"
    tar -C "$dir" --strip-components=1 -xf "$dir.tar.xz"
    # The AppImage ships the library, so it ships the license text too.
    mkdir -p "$stack_licenses_dir/$name"
    find "$dir" -maxdepth 1 \( -name 'COPYING*' -o -name 'LICENSE*' \) \
        -exec cp -r {} "$stack_licenses_dir/$name/" \;
    echo "== building $name"
    # The output is long. Show only the end of it, and only when the build fails.
    if ! { meson setup "$dir/_build" "$dir" --prefix=/usr --libdir=lib/x86_64-linux-gnu \
        --buildtype=release --wrap-mode=nodownload "$@" &&
        meson install -C "$dir/_build"; } >"$dir.log" 2>&1; then
        tail -n 40 "$dir.log" >&2
        return 1
    fi
    ldconfig
}

build_gtk_stack() {
    build_library glib "$glib_url" "$glib_sha256" -Dtests=false -Dintrospection=disabled
    build_library wayland "$wayland_url" "$wayland_sha256" -Dtests=false -Ddocumentation=false
    build_library harfbuzz "$harfbuzz_url" "$harfbuzz_sha256" \
        -Dtests=disabled -Ddocs=disabled -Dfreetype=enabled -Dglib=enabled -Dgobject=disabled \
        -Dicu=disabled -Dcairo=disabled
    build_library cairo "$cairo_url" "$cairo_sha256" \
        -Dtests=disabled -Dglib=enabled -Dfontconfig=enabled -Dfreetype=enabled
    build_library pango "$pango_url" "$pango_sha256" \
        -Dintrospection=disabled -Dbuild-testsuite=false -Dbuild-examples=false
    # ponytail: no GStreamer backend. Add it with the media tasks that play video in GTK.
    build_library gtk "$gtk_url" "$gtk_sha256" \
        -Dintrospection=disabled -Dmedia-gstreamer=disabled -Dvulkan=disabled \
        -Dprint-cups=disabled -Dbuild-tests=false -Dbuild-testsuite=false \
        -Dbuild-examples=false -Dbuild-demos=false -Ddocumentation=false
    # No optional GTK module is built, but linuxdeploy-plugin-gtk copies this folder.
    mkdir -p /usr/lib/x86_64-linux-gnu/gtk-4.0
    build_library libadwaita "$libadwaita_url" "$libadwaita_sha256" \
        -Dintrospection=disabled -Dvapi=false -Dtests=false -Dexamples=false
}
