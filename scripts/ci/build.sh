#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Build the app, run the Meson tests, then run the Cargo tests.
set -euo pipefail
cd "$(dirname "$0")/../.."
# Configure again, but keep `_build/target`: it holds the compiled crates (CI cache).
if [[ -d _build ]]; then
  find _build -mindepth 1 -maxdepth 1 ! -name target -exec rm -rf {} +
fi
# Development profile: a debug build is much faster. The package builds cover release.
meson setup _build -Dprofile=development
meson compile -C _build
meson test -C _build --print-errorlogs
# The same target folder as Meson, so the dependencies compile one time.
CARGO_TARGET_DIR="$PWD/_build/target" cargo test --workspace
