#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Map a semver version to the version format of a package manager.
# Usage: version-map.sh <deb|rpm|arch> <version>
#        version-map.sh --self-test
# You can also source this file and call `map_version`.

map_version() {
    local format=$1 version=$2
    if [[ ! $version =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]]; then
        echo "invalid version: '$version'" >&2
        return 1
    fi
    case $format in
    # `~` sorts before the final release.
    deb | rpm) echo "${version/-/\~}" ;;
    # pacman sorts a letter suffix before the final release.
    arch) echo "${version/-/}" ;;
    *)
        echo "unknown format: '$format'" >&2
        return 1
        ;;
    esac
}

self_test() {
    local format input expected actual failed=0
    while read -r format input expected; do
        actual=$(map_version "$format" "$input" 2>/dev/null) || actual=error
        if [[ $actual != "$expected" ]]; then
            echo "FAIL: $format $input: got '$actual', expected '$expected'" >&2
            failed=1
        fi
    done <<'CASES'
deb 0.1.0-alpha.1 0.1.0~alpha.1
rpm 0.1.0-alpha.1 0.1.0~alpha.1
arch 0.1.0-alpha.1 0.1.0alpha.1
deb 1.2.3 1.2.3
arch 1.2.3 1.2.3
deb v1.2.3 error
rpm 1.2.3-rc-1 error
zip 1.2.3 error
CASES
    [[ $failed == 0 ]] && echo "version-map self-test passed"
    return "$failed"
}

if [[ ${BASH_SOURCE[0]} == "$0" ]]; then
    set -euo pipefail
    if [[ ${1:-} == --self-test ]]; then
        self_test
    else
        map_version "${1:?usage: $0 <format> <version>}" "${2:?usage: $0 <format> <version>}"
    fi
fi
