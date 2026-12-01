// SPDX-License-Identifier: GPL-3.0-or-later

//! Build script: checks the API credentials and links `TDLib`.
//!
//! The credentials go to a generated file in `OUT_DIR`, not to `cargo:rustc-env`,
//! because Cargo prints both in `-vv` output. Nothing here prints a value.

use std::path::Path;
use std::{env, fs, process};

#[path = "src/credentials.rs"]
mod credentials;

const API_ID_ENV: &str = "TELEGRAPH_API_ID";
const API_HASH_ENV: &str = "TELEGRAPH_API_HASH";

fn main() {
    println!("cargo:rerun-if-env-changed={API_ID_ENV}");
    println!("cargo:rerun-if-env-changed={API_HASH_ENV}");
    write_credentials();
    link_tdlib();
}

/// Validates the credentials and writes them as Rust constants.
fn write_credentials() {
    let api_id = env::var(API_ID_ENV).ok();
    let api_hash = env::var(API_HASH_ENV).ok();
    let credentials = credentials::validate(api_id.as_deref(), api_hash.as_deref())
        .unwrap_or_else(|problem| fail(problem.describe()));
    let source = format!(
        "pub(crate) const API_ID: i32 = {};\npub(crate) const API_HASH: &str = {:?};\n",
        credentials.api_id, credentials.api_hash
    );
    let out_dir = env::var("OUT_DIR").expect("Cargo sets OUT_DIR for build scripts");
    fs::write(Path::new(&out_dir).join("credentials.rs"), source)
        .unwrap_or_else(|error| fail(&format!("cannot write the credentials file: {error}")));
}

/// Stops the build with the message of the task spec and the reason.
fn fail(detail: &str) -> ! {
    eprintln!(
        "error: {API_ID_ENV} and {API_HASH_ENV} must be set. See README \"API credentials\"."
    );
    eprintln!("detail: {detail}");
    process::exit(1);
}

/// Stops the build for a problem that is not about the credentials.
#[cfg(feature = "local-tdlib")]
fn fail_other(detail: &str) -> ! {
    eprintln!("error: {detail}");
    process::exit(1);
}

/// Links the prebuilt `TDLib` that `tdlib-rs` downloads.
#[cfg(not(feature = "local-tdlib"))]
fn link_tdlib() {
    tdlib_rs::build::build(None);
}

/// Links the `TDLib` in `LOCAL_TDLIB_PATH` (the folder with `lib/` and `include/`).
#[cfg(feature = "local-tdlib")]
fn link_tdlib() {
    println!("cargo:rerun-if-env-changed=LOCAL_TDLIB_PATH");
    let path = env::var("LOCAL_TDLIB_PATH").unwrap_or_else(|_| {
        fail_other("LOCAL_TDLIB_PATH must be set with the local-tdlib feature")
    });
    println!("cargo:rustc-link-search=native={path}/lib");
    println!("cargo:rustc-link-lib=dylib=tdjson");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{path}/lib");
}
