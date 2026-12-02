#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Fails when a language in po/LINGUAS has a missing, untranslated, or fuzzy .po file.
set -euo pipefail

cd "$(dirname "$0")"

export LC_ALL=C
status=0

for file in *.po; do
  grep -qx "${file%.po}" LINGUAS || { echo "$file is not in LINGUAS" >&2; status=1; }
done

while read -r lang; do
  if [[ ! -f "$lang.po" ]]; then
    echo "$lang: missing $lang.po" >&2
    status=1
    continue
  fi
  # msgfmt prints the statistics on stderr. Any untranslated or fuzzy count is a failure.
  summary=$(msgfmt --check --statistics -o /dev/null "$lang.po" 2>&1) || status=1
  echo "$lang: $summary"
  [[ $summary =~ (fuzzy|untranslated) ]] && status=1
done < LINGUAS

exit "$status"
