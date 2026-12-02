#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
set -euo pipefail
cd "$(dirname "$0")/../.."
# `mod config` needs src/config.rs, which Meson generates. A stub is enough to format.
if [[ ! -e src/config.rs ]]; then
  echo '// stub' > src/config.rs
  trap 'rm -f src/config.rs' EXIT
fi
cargo fmt --all -- --check
