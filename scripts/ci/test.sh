#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
set -euo pipefail
cd "$(dirname "$0")/../.."
rm -rf _build-test
meson setup _build-test -Dprofile=development
cargo test --workspace
