#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# `meson setup` generates src/config.rs, which clippy needs.
set -euo pipefail
cd "$(dirname "$0")/../.."
rm -rf _build-clippy
meson setup _build-clippy -Dprofile=development
cargo clippy --workspace --all-targets --all-features -- -D warnings
