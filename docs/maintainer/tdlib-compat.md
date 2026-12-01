# TDLib prebuilt compatibility check (M0-09)

Date: 2026-12-01. Binary: `cargo build --release` with `tdlib-rs 1.4.0` (TDLib 1.8.61),
features `download-tdlib` and `static`, dummy API credentials.

## How to repeat

```sh
cargo build --release
scripts/check-binary-deps.sh target/release/telegraph
WITH_LIBCXX=1 \
TELEGRAPH_SCHEMA_DIR=_build/data \
TELEGRAPH_RESOURCES_FILE=_build/data/resources/telegraph.gresource \
    scripts/smoke-containers.sh target/release/telegraph
```

The smoke script installs the GTK 4, libadwaita and Xvfb packages in each container. Then it runs
`--version` and a 5 s headless run with `G_DEBUG=fatal-criticals` (Cairo renderer, GL disabled).
Without `WITH_LIBCXX=1` it does not install libc++. The schema and the `GResource` come from a
Meson build (`_build`).

## Binary dependencies

| Item | Result |
|---|---|
| Highest `GLIBC_` symbol | 2.38 |
| OpenSSL, zlib | Static (not in `NEEDED`) |
| libstdc++ | Not used |
| **LLVM libc++ (`libc++.so.1`, `libc++abi.so.1`)** | **Dynamic. No target distribution installs it by default.** |

Without the `static` feature, the build links `libtdjson.so.1.8.61` dynamically with an rpath into
the build tree. That setup cannot ship. `static` was missing from the `tdlib-rs` build
dependencies. This task added it to `Cargo.toml` and `crates/telegraph-core/Cargo.toml`.

## Results

Run 1: no libc++ package installed. All 9 images fail at `--version`
(`error while loading shared libraries: libc++.so.1`).

Run 2: with the distribution libc++ package installed (`WITH_LIBCXX=1`):

| Distro | glibc | Result | Notes |
|---|---|---|---|
| debian:testing | 2.43 | PASS | `libc++1` |
| ubuntu:25.10 | 2.42 | FAIL | End of life. `libc++1` installs the libs in `/usr/lib/llvm-20/lib`, outside the linker path. |
| ubuntu:26.04 | 2.43 | PASS | `libc++1` (universe) |
| fedora:43 | 2.42 | PASS | `libcxx libcxxabi` |
| fedora:44 | 2.43 | PASS | |
| fedora:45 | 2.44 | PASS | |
| opensuse/tumbleweed | 2.44 | FAIL | `--version` and TDLib start work. A GTK critical (`gdk_cairo_format_for_content: should not be reached`) aborts under `G_DEBUG=fatal-criticals`. Without that flag the app runs 5 s. Not a TDLib problem. |
| opensuse/leap:16.0 | 2.40 | FAIL | `--version` and TDLib start work. GTK 4.18.6 and libadwaita 1.7.5 are below the minimum (GTK 4.20, libadwaita 1.8). The GUI aborts on a GTK critical. |
| archlinux:latest | 2.44 | PASS | `libc++` |

The AppImage base image is not chosen yet (M0-13 decides it). Run the script with `EXTRA_IMAGES`
when it is.

## Findings

1. OpenSSL and zlib are static. The prebuilt TDLib is not the problem.
2. The prebuilt TDLib needs LLVM libc++ at run time. All targets can install it from their
   repositories, so the native packages must depend on it. Flatpak and AppImage must bundle it.
3. The binary needs glibc 2.38 or newer. Debian 12 and Ubuntu 22.04 are not supported.
4. Ubuntu 25.10 is past its end of life. Ubuntu 26.04 replaces it as the Ubuntu target.
5. openSUSE Leap 16.0 does not have libadwaita 1.8. Check whether Leap 16.1 does (M0-13 gate).
6. The Tumbleweed GTK critical is open. See the follow-ups in the task report.
