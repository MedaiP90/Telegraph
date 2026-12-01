#!/usr/bin/env bash
# Print the dynamic dependencies of a binary: NEEDED libraries, the highest
# required GLIBC symbol version, and whether OpenSSL, zlib and libstdc++ are dynamic.
# Usage: scripts/check-binary-deps.sh <binary>
set -euo pipefail

binary=${1:?usage: $0 <binary>}

needed=$(readelf -d "$binary" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p')
echo "== NEEDED libraries"
echo "$needed"

echo "== Highest GLIBC version"
# Sort by version number, not by text, so 2.9 < 2.34.
glibc=$(objdump -T "$binary" | grep -o 'GLIBC_[0-9.]*' | sort -uV | tail -n 1 || true)
echo "${glibc:-none}"

echo "== Dynamic libraries of interest"
for library in libssl libcrypto libz libstdc++; do
    if grep -q "^$library\." <<<"$needed"; then
        echo "$library: dynamic"
    else
        echo "$library: not dynamic (static or absent)"
    fi
done
