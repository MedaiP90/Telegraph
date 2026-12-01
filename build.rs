// SPDX-License-Identifier: GPL-3.0-or-later

//! Build script: links `TDLib` and sets the run-time search path of the library.
//!
//! The core crate does the same for its own binaries, tests, and examples. Cargo does not pass
//! link arguments from a dependency to the final binary, so the app crate repeats it.

/// Links the `TDLib` in `LOCAL_TDLIB_PATH` (the folder with `lib/` and `include/`) when the
/// variable is set. Otherwise links the prebuilt `TDLib` that `tdlib-rs` downloads.
fn link_tdlib() {
    println!("cargo:rerun-if-env-changed=LOCAL_TDLIB_PATH");
    match std::env::var("LOCAL_TDLIB_PATH") {
        Ok(path) if !path.is_empty() => {
            println!("cargo:rustc-link-search=native={path}/lib");
            println!("cargo:rustc-link-lib=dylib=tdjson");
            println!("cargo:rustc-link-arg=-Wl,-rpath,{path}/lib");
        }
        _ => tdlib_rs::build::build(None),
    }
}

fn main() {
    link_tdlib();
}
