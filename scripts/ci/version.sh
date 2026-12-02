#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# The Meson version must equal the Cargo workspace version.
set -euo pipefail
cd "$(dirname "$0")/../.."
meson_version=$(sed -n "/^project(/,/^)/ s/^ *version: *'\([^']*\)'.*/\1/p" meson.build)
cargo_version=$(sed -n '/^\[workspace.package\]/,/^\[/ s/^version = "\(.*\)"/\1/p' Cargo.toml)
if [[ -z "$meson_version" || "$meson_version" != "$cargo_version" ]]; then
  echo "version mismatch: meson='$meson_version' cargo='$cargo_version'" >&2
  exit 1
fi
echo "version $meson_version"
