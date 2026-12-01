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
`--version` and a 5 s headless run with `G_DEBUG=fatal-criticals` (Cairo renderer, GL disabled,
24-bit virtual screen).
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

Run without a libc++ package: all images fail at `--version`
(`error while loading shared libraries: libc++.so.1`).

Final run, with the libc++ package of the distribution installed (`WITH_LIBCXX=1`):

| Distro | glibc | Result | Notes |
|---|---|---|---|
| debian:testing | 2.43 | PASS | `libc++1` |
| ubuntu:26.04 | 2.43 | PASS | `libc++1` (universe) |
| fedora:43 | 2.42 | PASS | `libcxx libcxxabi` |
| fedora:44 | 2.43 | PASS | |
| fedora:45 | 2.44 | PASS | |
| opensuse/tumbleweed | 2.44 | PASS | `libc++1 libc++abi1` |
| opensuse/leap:16.0 | 2.40 | FAIL | GTK 4.18.6, libadwaita 1.7.5. Below the minimum. See D-029. |
| opensuse/leap:16.1 | 2.40 | FAIL | Same as Leap 16.0. See D-029. |
| archlinux:latest | 2.44 | PASS | `libc++` |

On Leap, `--version` and the TDLib start work. The GUI aborts on a GTK CSS assertion
(`gtk_css_section_get_bytes: assertion 'section != NULL' failed`).

Ubuntu 25.10 is not in the final list. It is past its end of life, and its libc++ package puts the
libraries outside the linker path. It failed in the earlier runs.

The AppImage base image is not chosen yet (M0-13 decides it). Run the script with `EXTRA_IMAGES`
when it is.

## Decisions

- D-028: keep the prebuilt TDLib. Native packages depend on libc++. Flatpak and AppImage bundle it.
- D-029: the minimum stays GTK 4.20 and libadwaita 1.8. Leap users use the Flatpak or the AppImage.
- D-027: `LOCAL_TDLIB_PATH` selects a local TDLib. There is no `local-tdlib` Cargo feature.

## Findings

1. OpenSSL and zlib are static. The prebuilt TDLib is not the problem.
2. The prebuilt TDLib needs LLVM libc++ at run time. All targets install it from their
   repositories.
3. The binary needs glibc 2.38 or newer. Debian 12 and Ubuntu 22.04 are not supported.
4. openSUSE Leap does not have GTK 4.20 and libadwaita 1.8.
5. `xvfb-run` on openSUSE defaults to an 8-bit screen, and GTK reports criticals there. The smoke
   script sets a 24-bit screen.
