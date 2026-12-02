#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
set -euo pipefail
cd "$(dirname "$0")/../.."
rm -rf _build
meson setup _build
meson compile -C _build
meson test -C _build --print-errorlogs
