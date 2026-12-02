#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Installs the build dependencies in a Fedora CI container. Not needed on a developer machine.
set -euo pipefail

dnf install -y -q gcc gcc-c++ git tar zstd meson gettext glib2-devel gtk4-devel \
  libadwaita-devel desktop-file-utils appstream libcxx libcxxabi libcxx-devel libcxxabi-devel
# A fixed version: a new Rust release makes the cached crates useless, and a cache with
# an unchanged key is not saved again. The package scripts hold the version.
rust_version=$(sed -n 's/^RUST_VERSION=//p' "$(dirname "$0")/../package/common.sh")
curl -fsSL https://sh.rustup.rs |
  sh -s -- -y --profile minimal --default-toolchain "${rust_version:?}" -c clippy -c rustfmt
if [[ -n "${GITHUB_PATH:-}" ]]; then
  echo "$HOME/.cargo/bin" >> "$GITHUB_PATH"
fi
# The checkout folder belongs to another user in the container.
git config --global --add safe.directory "$PWD"
