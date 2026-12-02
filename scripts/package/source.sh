#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Write `dist/telegraph-<version>.tar.xz`: the committed source and all crates.
# Usage: scripts/package/source.sh <version>
# Needs git, cargo, and xz. The build of the archive still downloads TDLib.
set -euo pipefail

version=${1:?usage: $0 <version>}
repo_root=$(cd "$(dirname "$0")/../.." && pwd)
name=telegraph-$version
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT

git -C "$repo_root" archive --prefix="$name/" HEAD | tar -C "$work_dir" -xf -
(
    cd "$work_dir/$name"
    mkdir -p .cargo
    # Cargo finds this file when the build folder is inside the source folder.
    cargo vendor --locked --quiet vendor >.cargo/config.toml
)
mkdir -p "$repo_root/dist"
tar -C "$work_dir" --sort=name --owner=0 --group=0 -cJf "$repo_root/dist/$name.tar.xz" "$name"
echo "written to dist/: $name.tar.xz"
