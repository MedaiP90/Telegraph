#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Run a package script in a container of its target distribution.
# Usage: scripts/package/in-container.sh <appimage|deb|fedora|opensuse|arch> <version> [image]
# Environment: TELEGRAPH_API_ID, TELEGRAPH_API_HASH (required),
#              CONTAINER_ENGINE (default: first of podman, docker)
set -euo pipefail

usage="usage: $0 <appimage|deb|fedora|opensuse|arch> <version> [image]"
format=${1:?$usage}
version=${2:?$usage}
case $format in
appimage) image=ubuntu:24.04 ;;
deb) image=ubuntu:26.04 ;;
fedora) image=fedora:44 ;;
opensuse) image=opensuse/tumbleweed ;;
arch) image=archlinux:latest ;;
*)
    echo "$usage" >&2
    exit 1
    ;;
esac
image=${3:-$image}
: "${TELEGRAPH_API_ID:?must be set}" "${TELEGRAPH_API_HASH:?must be set}"

repo_root=$(cd "$(dirname "$0")/../.." && pwd)
engine=${CONTAINER_ENGINE:-$(command -v podman || command -v docker)}
mkdir -p "$repo_root/dist"

# The images have no git, which the script needs to copy the source tree.
setup=':'
case $image in
opensuse/*) setup='zypper -q --non-interactive install git-core tar gzip' ;; # zypper writes errors to stdout
fedora:*) setup='dnf install -y -q git-core tar >/dev/null' ;;
debian:* | ubuntu:*) setup='apt-get update -qq && apt-get install -y -qq git >/dev/null' ;;
archlinux:*) setup='pacman -Syu --noconfirm --quiet git >/dev/null' ;;
esac

# The credentials pass by name, so their values do not show in the process list.
exec "$engine" run --rm \
    -e TELEGRAPH_API_ID -e TELEGRAPH_API_HASH \
    -v "$repo_root:/src:ro" -v "$repo_root/dist:/src/dist" \
    "$image" bash -c "$setup && exec /src/scripts/package/$format.sh \"\$1\"" bash "$version"
