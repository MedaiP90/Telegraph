#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
set -euo pipefail
cd "$(dirname "$0")/../.."
rm -rf _build
# Development profile: a debug build is much faster. The package builds cover release.
meson setup _build -Dprofile=development
meson compile -C _build
meson test -C _build --print-errorlogs
