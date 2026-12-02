#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Print the version that the release workflows build, and check it.
# Usage: scripts/package/release-version.sh <beta|stable> <publish: true|false>
# Environment: GITHUB_REF_TYPE, GITHUB_REF_NAME (set by GitHub Actions)
#
# The version comes from a `v<version>` tag. Without such a tag (dry run), it comes
# from the newest release of the metainfo file.
set -euo pipefail

usage="usage: $0 <beta|stable> <true|false>"
channel=${1:?$usage}
publish=${2:?$usage}
cd "$(dirname "$0")/../.."
source scripts/package/version-map.sh

fail() {
    echo "error: $*" >&2
    exit 1
}

if [[ ${GITHUB_REF_TYPE:-} == tag && ${GITHUB_REF_NAME:-} == v[0-9]* ]]; then
    tag_version=${GITHUB_REF_NAME#v}
else
    tag_version=
fi
version=${tag_version:-$(sed -n 's/.*<release version="\([^"]*\)".*/\1/p' \
    data/io.github.MedaiP90.Telegraph.metainfo.xml | head -n 1)}

# Rejects a version that a package manager cannot read.
map_version deb "$version" >/dev/null
scripts/release-notes.py "$version" >/dev/null

if [[ $publish == true ]]; then
    [[ -n $tag_version ]] || fail "a release needs a 'v<version>' tag"
    meson_version=$(scripts/ci/version.sh | cut -d' ' -f2)
    [[ $version == "$meson_version" ]] ||
        fail "tag version '$version' differs from the Meson version '$meson_version'"
    case $channel in
    beta) [[ $version == *-* ]] || fail "a pre-release version needs a suffix: '$version'" ;;
    stable) [[ $version != *-* ]] || fail "a release version has no suffix: '$version'" ;;
    *) fail "unknown channel: '$channel'" ;;
    esac
fi
echo "$version"
