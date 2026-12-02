// SPDX-License-Identifier: GPL-3.0-or-later

//! Build script: links the prebuilt `TDLib` that `tdlib-rs` downloads.
//!
//! The core crate does the same for its own binaries, tests, and examples. Cargo does not pass
//! link arguments from a dependency to the final binary, so the app crate repeats it.

fn main() {
    tdlib_rs::build::build(None);
}
