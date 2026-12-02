#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Build `telegraph-<version>-1-x86_64.pkg.tar.zst` and check it with namcap.
# Usage: scripts/package/arch.sh <version>
source "$(dirname "$0")/common.sh"

version=$(map_version arch "${1:?usage: $0 <version>}")
require_environment

# `rust` of Arch is new enough, so this script does not use rustup.
install_dependencies() {
    # shellcheck source=/dev/null  # defines `depends` and `makedepends`
    source "$repo_root/build-aux/arch/PKGBUILD"
    pacman -Syu --noconfirm --needed --quiet base-devel git namcap \
        "${depends[@]}" "${makedepends[@]}" >/dev/null
}

# `rust` and the other packages of the PKGBUILD are in the builder image too.
provision
prepare_source

package_dir=$work_dir/arch
cp -r "$source_dir/build-aux/arch" "$package_dir"
sed -i "s/^pkgver=.*/pkgver=$version/" "$package_dir/PKGBUILD"
tar -C "$work_dir" -czf "$package_dir/telegraph.tar.gz" telegraph

# makepkg refuses to run as root. The builder installs the dependencies with sudo.
useradd -m builder
echo 'builder ALL=(root) NOPASSWD: /usr/bin/pacman' >/etc/sudoers.d/builder
chown -R builder "$work_dir" ${CARGO_HOME:+"$CARGO_HOME"}
(
    cd "$package_dir"
    sudo -u builder --preserve-env=TELEGRAPH_API_ID,TELEGRAPH_API_HASH,CARGO_HOME \
        makepkg --syncdeps --noconfirm
)

package=$package_dir/telegraph-$version-1-x86_64.pkg.tar.zst
report=$(namcap "$package_dir/PKGBUILD" "$package")
echo "$report"
if grep -q ' E: ' <<<"$report"; then
    echo "namcap reports errors" >&2
    exit 1
fi
publish "$package"
