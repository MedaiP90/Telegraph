#!/usr/bin/env bash
# Start the binary in a container of each target distribution.
# Per image: (1) `--version`, (2) a 5 s headless GUI run with G_DEBUG=fatal-criticals.
# Exit code is non-zero when any image fails. Prints a table row per image.
#
# Usage: scripts/smoke-containers.sh <binary>
# Environment:
#   TELEGRAPH_RESOURCES_FILE  GResource bundle to mount (needed for the GUI run)
#   TELEGRAPH_SCHEMA_DIR      folder with the compiled gschemas.compiled (needed for the GUI run)
#   IMAGES                    replace the default image list
#   EXTRA_IMAGES              space separated images to test in addition to the default list
#   WITH_LIBCXX               set to 1 to also install the libc++ runtime packages
#   CONTAINER_ENGINE          podman or docker (default: first one found)
set -euo pipefail

binary=$(realpath "${1:?usage: $0 <binary>}")
resources=${TELEGRAPH_RESOURCES_FILE:-}
schema_dir=${TELEGRAPH_SCHEMA_DIR:-}
engine=${CONTAINER_ENGINE:-$(command -v podman || command -v docker)}

# Targets of the plan (Ubuntu 25.10 is end of life), plus newer tags that exist on the registry.
images="debian:testing ubuntu:26.04 fedora:43 fedora:44 fedora:45
opensuse/tumbleweed opensuse/leap:16.0 opensuse/leap:16.1 archlinux:latest ${EXTRA_IMAGES:-}"
images=${IMAGES:-$images}

# Installs the GTK 4, libadwaita and Xvfb runtime packages for the distribution of the image.
install_script='
. /etc/os-release
case "$ID" in
debian|ubuntu) export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq && apt-get install -y -qq libgtk-4-1 libadwaita-1-0 xvfb xauth >/dev/null ;;
fedora) dnf install -y -q gtk4 libadwaita xorg-x11-server-Xvfb xauth >/dev/null ;;
opensuse*) zypper -q --non-interactive install libgtk-4-1 libadwaita-1-0 xvfb-run xauth >/dev/null ;;
arch) pacman -Syu --noconfirm --quiet gtk4 libadwaita xorg-server-xvfb xorg-xauth >/dev/null ;;
*) echo "unsupported distribution: $ID"; exit 1 ;;
esac
if [ "${WITH_LIBCXX:-}" = 1 ]; then
    case "$ID" in
    debian|ubuntu) apt-get install -y -qq libc++1 >/dev/null ;;
    fedora) dnf install -y -q libcxx libcxxabi >/dev/null ;;
    opensuse*) zypper -q --non-interactive install libc++1 libc++abi1 >/dev/null ;;
    arch) pacman -S --noconfirm --quiet libc++ libc++abi >/dev/null ;;
    esac
fi
'

# Runs inside the container. Prints "glibc=<v>" and "gtk=<v>" lines, then runs the checks.
check_script='
echo "glibc=$(ldd --version | sed -n "1s/.* //p")"
/telegraph --version || { echo "FAIL: --version"; exit 1; }
missing=$(ldd /telegraph | grep "not found" || true)
[ -z "$missing" ] || { echo "FAIL: missing libraries: $missing"; exit 1; }
# `timeout` exits with 124 when the app still runs after 5 s. That means success.
status=0
G_DEBUG=fatal-criticals GSK_RENDERER=cairo GDK_DEBUG=gl-disable GSETTINGS_SCHEMA_DIR=/schemas TELEGRAPH_RESOURCES_FILE=/telegraph.gresource \
    timeout 5 xvfb-run -a -s "-screen 0 1280x1024x24" /telegraph || status=$?
[ "$status" -eq 124 ] || { echo "FAIL: GUI run exited with status $status"; exit 1; }
'

mounts=(-v "$binary:/telegraph:ro")
[ -z "$resources" ] || mounts+=(-v "$(realpath "$resources"):/telegraph.gresource:ro")
[ -z "$schema_dir" ] || mounts+=(-v "$(realpath "$schema_dir"):/schemas:ro")

failed=0
printf '| %-24s | %-6s | %-6s | %s |\n' distro glibc result notes
for image in $images; do
    log=$(mktemp)
    if "$engine" run -q --rm -e WITH_LIBCXX="${WITH_LIBCXX:-}" "${mounts[@]}" "$image" sh -c "$install_script"$'\n'"$check_script" >"$log" 2>&1; then
        result=PASS
    else
        result=FAIL
        failed=1
    fi
    glibc=$(sed -n 's/^glibc=//p' "$log" | head -n 1)
    notes=$(grep -E '^(FAIL|error|Gtk|GLib|\(|.*symbol lookup|.*version `)' "$log" | head -n 1 || true)
    printf '| %-24s | %-6s | %-6s | %s |\n' "$image" "${glibc:--}" "$result" "$notes"
    [ "$result" = PASS ] || cp "$log" "/tmp/smoke-$(tr '/:' '__' <<<"$image").log"
    rm -f "$log"
done
exit "$failed"
