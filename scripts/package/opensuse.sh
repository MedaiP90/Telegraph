#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Build `telegraph-<version>.suse.x86_64.rpm`. Usage: scripts/package/opensuse.sh <version>
source "$(dirname "$0")/common.sh"
source "$repo_root/scripts/package/rpm.sh"

version=$(map_version rpm "${1:?usage: $0 <version>}")
require_environment

install_dependencies() {
    # zypper writes errors to stdout, so the output stays visible.
    # `git-core` pulls `busybox-gawk`, which conflicts with the `gawk` of `rpm-build`.
    zypper -q --non-interactive install --force-resolution git-core tar gzip gawk rpm-build curl
    rpmspec --define "pkg_version $version" -q --buildrequires \
        "$repo_root/build-aux/opensuse/telegraph.spec" |
        xargs -d '\n' zypper -q --non-interactive install
    install_rustup
}

provision
prepare_source
spec=$source_dir/build-aux/opensuse/telegraph.spec
build_rpm "$spec" "$version" .suse
