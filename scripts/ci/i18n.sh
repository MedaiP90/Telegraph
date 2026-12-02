#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# The .pot and .po files must be up to date, and the translations complete.
set -euo pipefail
cd "$(dirname "$0")/../.."
po/update-pot.sh
git diff --exit-code po/
po/check-translations.sh
