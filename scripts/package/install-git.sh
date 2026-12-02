#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Install git in a plain distribution image. The package scripts need it to copy
# the source tree. Does nothing when git is there.
set -eu

command -v git >/dev/null && exit 0
. /etc/os-release
case "$ID" in
debian | ubuntu) apt-get update -qq && apt-get install -y -qq git >/dev/null ;;
fedora) dnf install -y -q git-core tar >/dev/null ;;
opensuse*) zypper -q --non-interactive install git-core tar gzip ;; # zypper writes errors to stdout
arch) pacman -Syu --noconfirm --quiet git >/dev/null ;;
*)
    echo "unsupported distribution: $ID" >&2
    exit 1
    ;;
esac
