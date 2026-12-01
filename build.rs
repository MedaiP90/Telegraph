// SPDX-License-Identifier: GPL-3.0-or-later

//! Build script: links `TDLib` and sets the run-time search path of the library.
//!
//! The core crate does the same for its own binaries, tests, and examples. Cargo does not pass
//! link arguments from a dependency to the final binary, so the app crate repeats it.

/// Links the prebuilt `TDLib` that `tdlib-rs` downloads.
#[cfg(not(feature = "local-tdlib"))]
fn link_tdlib() {
    tdlib_rs::build::build(None);
}

/// Links the `TDLib` in `LOCAL_TDLIB_PATH` (the folder with `lib/` and `include/`).
#[cfg(feature = "local-tdlib")]
fn link_tdlib() {
    println!("cargo:rerun-if-env-changed=LOCAL_TDLIB_PATH");
    let path = std::env::var("LOCAL_TDLIB_PATH").unwrap_or_else(|_| {
        eprintln!("error: LOCAL_TDLIB_PATH must be set with the local-tdlib feature");
        std::process::exit(1);
    });
    println!("cargo:rustc-link-search=native={path}/lib");
    println!("cargo:rustc-link-lib=dylib=tdjson");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{path}/lib");
}

fn main() {
    link_tdlib();
}
