#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Build `telegraph_<version>_amd64.deb`. Usage: scripts/package/deb.sh <version>
source "$(dirname "$0")/common.sh"

version=$(map_version deb "${1:?usage: $0 <version>}")
require_environment

export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -y -qq build-essential ca-certificates curl dpkg-dev git >/dev/null
prepare_source

cp -r "$source_dir/build-aux/debian" "$source_dir/debian"
cat >"$source_dir/debian/changelog" <<EOF
telegraph ($version) unstable; urgency=medium

  * Release $version.

 -- MedaiP90 <MedaiP90@users.noreply.github.com>  $(date -R)
EOF

cd "$source_dir"
apt-get build-dep -y -qq ./ >/dev/null
install_rustup
dpkg-buildpackage -b -us -uc
publish "$work_dir/telegraph_${version}_amd64.deb"
