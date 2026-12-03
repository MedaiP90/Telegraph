#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Install a package in a clean container, then run `--version` and a 5 s headless GUI run.
# Usage: scripts/package/smoke.sh <package-file> <image>
# Environment: CONTAINER_ENGINE (default: first of podman, docker)
set -euo pipefail

usage="usage: $0 <package-file> <image>"
package=$(realpath "${1:?$usage}")
image=${2:?$usage}
engine=${CONTAINER_ENGINE:-$(command -v podman || command -v docker)}
# GitHub artifacts drop the executable bit. The container mount is read-only, so set it here.
if [[ $package == *.AppImage ]]; then chmod +x "$package"; fi

# The package manager resolves the runtime dependencies. Only the test tools are extra.
# An AppImage also needs the host libraries that it does not bundle (graphics and fonts).
script='
set -e
file=/pkg/$1
. /etc/os-release
case "$ID" in
debian|ubuntu) export DEBIAN_FRONTEND=noninteractive; apt-get update -qq
    apt-get install -y -qq xvfb xauth >/dev/null ;;
fedora) dnf install -y -q xorg-x11-server-Xvfb xauth >/dev/null ;;
opensuse*) zypper -q --non-interactive install xvfb-run xauth >/dev/null ;;
arch) pacman -Syu --noconfirm --quiet xorg-server-xvfb xorg-xauth >/dev/null ;;
esac
case "$file" in
*.deb) apt-get install -y -qq "$file" >/dev/null ;;
*.suse.*.rpm) zypper -q --non-interactive --no-gpg-checks install "$file" >/dev/null ;;
*.rpm) dnf install -y -q --nogpgcheck "$file" >/dev/null ;;
*.pkg.tar.zst) pacman -U --noconfirm "$file" >/dev/null ;;
*.AppImage)
    case "$ID" in
    debian|ubuntu) apt-get install -y -qq libcom-err2 libgpg-error0 libgl1 libegl1 libfontconfig1 libharfbuzz0b libfribidi0 libx11-6 libwayland-client0 fonts-dejavu-core >/dev/null ;;
    fedora) dnf install -y -q mesa-libGL mesa-libEGL fontconfig harfbuzz fribidi libX11 libwayland-client dejavu-sans-fonts >/dev/null ;;
    opensuse*) zypper -q --non-interactive install libcom_err2 Mesa-libGL1 Mesa-libEGL1 fontconfig libharfbuzz0 libfribidi0 libX11-6 libwayland-client0 dejavu-fonts >/dev/null ;;
    esac
    export APPIMAGE_EXTRACT_AND_RUN=1 ;;
esac
case "$file" in
*.AppImage) app=$file ;;
*) app=telegraph
    test -f /usr/share/licenses/telegraph/LICENSE.tdlib
    test -f /usr/share/dbus-1/services/io.github.MedaiP90.Telegraph.service ;;
esac
"$app" --version
# `timeout` exits with 124 when the app still runs after 5 s. That means success.
status=0
G_DEBUG=fatal-criticals GSK_RENDERER=cairo GDK_DEBUG=gl-disable \
    timeout 5 xvfb-run -a -s "-screen 0 1280x1024x24" "$app" || status=$?
[ "$status" -eq 124 ] || { echo "FAIL: GUI run exited with status $status"; exit 1; }
echo PASS
'

"$engine" run -q --rm -v "$(dirname "$package"):/pkg:ro" "$image" \
    sh -c "$script" sh "$(basename "$package")"
