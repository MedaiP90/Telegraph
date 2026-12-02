# SPDX-License-Identifier: GPL-3.0-or-later
# Shared steps of the package scripts. Source this file, do not run it.
# The package scripts run as root inside a container of the target distribution.

set -euo pipefail

# Must match `rust-version` in Cargo.toml. Distribution toolchains are older.
RUST_VERSION=1.100.0

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
dist_dir=$repo_root/dist
work_dir=/tmp/telegraph-package
source_dir=$work_dir/telegraph

source "$repo_root/scripts/package/version-map.sh"

# rustup installs here. `in-container.sh` can move CARGO_HOME to a cache folder.
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$HOME/.cargo/bin:$PATH"

# Fails early when the build cannot succeed.
require_environment() {
    # The build of a builder image needs no credentials and gets none.
    if [[ -n ${TELEGRAPH_PREPARE_ONLY:-} ]]; then
        return
    fi
    if [[ ! -f /.dockerenv && ! -f /run/.containerenv && -z ${CI:-} ]]; then
        echo "run this script in a container: scripts/package/in-container.sh" >&2
        exit 1
    fi
    : "${TELEGRAPH_API_ID:?must be set}" "${TELEGRAPH_API_HASH:?must be set}"
}

# Runs `install_dependencies` of the caller. A builder image already ran it.
# With TELEGRAPH_PREPARE_ONLY, the script stops here (builder image build).
provision() {
    if [[ -z ${TELEGRAPH_BUILDER_IMAGE:-} ]]; then
        install_dependencies
    fi
    if [[ -n ${TELEGRAPH_PREPARE_ONLY:-} ]]; then
        exit 0
    fi
}

install_rustup() {
    # The build dependencies also install the distribution Rust. rustup takes priority in PATH.
    export RUSTUP_INIT_SKIP_PATH_CHECK=yes
    curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs |
        sh -s -- -y --profile minimal --default-toolchain "$RUST_VERSION"
}

# Copies the source tree, because Meson writes `src/config.rs` into it.
# Ignored files (build folders, `.env.local`) stay out.
prepare_source() {
    rm -rf "$work_dir"
    mkdir -p "$source_dir"
    git -c safe.directory="$repo_root" -C "$repo_root" \
        ls-files -z --cached --others --exclude-standard |
        while IFS= read -r -d '' file; do
            [[ -e $repo_root/$file ]] && printf '%s\0' "$file"
        done |
        tar -C "$repo_root" --null -T - -cf - | tar -C "$source_dir" -xf -
}

# Copies a package to `dist/` and gives it to the owner of that folder.
publish() {
    mkdir -p "$dist_dir"
    cp "$@" "$dist_dir/"
    local file
    for file in "$@"; do
        chown --reference="$dist_dir" "$dist_dir/$(basename "$file")"
    done
    echo "written to dist/: ${*##*/}"
}
