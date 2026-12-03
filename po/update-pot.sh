#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Regenerates po/telegraph.pot and merges it into every language in po/LINGUAS.
set -euo pipefail

cd "$(dirname "$0")/.."

# No line wrapping: the wrap algorithm differs between gettext versions and CI must give no diff.
pot=po/telegraph.pot

# Rust files use the C parser. Data and UI files use the built-in ITS rules.
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
grep '\.rs$' po/POTFILES.in > "$tmp/rust.txt" || true
grep -v '\.rs$' po/POTFILES.in > "$tmp/data.txt"

common=(--from-code=UTF-8 --add-comments --sort-by-file --package-name=telegraph
  --msgid-bugs-address=https://github.com/MedaiP90/Telegraph/issues)

xgettext "${common[@]}" --files-from="$tmp/data.txt" --output="$tmp/data.pot"
parts=("$tmp/data.pot")
if [[ -s "$tmp/rust.txt" ]]; then
  xgettext "${common[@]}" --language=C \
    --keyword=gettext --keyword=ngettext:1,2 \
    --keyword=pgettext:1c,2 --keyword=npgettext:1c,2,3 \
    --keyword=gettext_noop --keyword=ngettext_noop:1,2 \
    --files-from="$tmp/rust.txt" --output="$tmp/rust.pot"
  parts=("$tmp/rust.pot" "${parts[@]}")
fi
msgcat --no-wrap --use-first --sort-by-file --output-file="$pot" "${parts[@]}"

# Fixed creation date: a second run must give no diff.
sed -i -e 's/^"POT-Creation-Date:.*/"POT-Creation-Date: 2026-12-01 00:00+0000\\n"/' \
  -e 's/charset=CHARSET/charset=UTF-8/' "$pot"

while read -r lang; do
  if [[ -f "po/$lang.po" ]]; then
    msgmerge --no-wrap --update --backup=none --quiet "po/$lang.po" "$pot"
  else
    msginit --no-wrap --no-translator --locale="$lang" --input="$pot" --output-file="po/$lang.po"
  fi
done < po/LINGUAS
