#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Build `telegraph-<version>.fc<N>.x86_64.rpm`. Usage: scripts/package/fedora.sh <version>
source "$(dirname "$0")/common.sh"
source "$repo_root/scripts/package/rpm.sh"

version=$(map_version rpm "${1:?usage: $0 <version>}")
require_environment

dnf install -y -q git tar rpm-build dnf-plugins-core curl >/dev/null
prepare_source
spec=$source_dir/build-aux/fedora/telegraph.spec
dnf builddep -y -q --define "pkg_version $version" "$spec" >/dev/null
install_rustup
build_rpm "$spec" "$version" "$(rpm --eval '%{?dist}')"
