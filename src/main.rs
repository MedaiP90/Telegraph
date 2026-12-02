// SPDX-License-Identifier: GPL-3.0-or-later

//! Telegraph application entry point.

use std::env;

use adw::prelude::*;
use gtk::{gio, glib};

mod application;
#[expect(dead_code, reason = "later tasks use the remaining constants")]
mod config;
mod duration;
mod logging;
mod session;
mod ui;

use application::TelegraphApplication;

/// Environment variable that overrides the `GResource` path (`meson devenv`).
const RESOURCES_FILE_ENV: &str = "TELEGRAPH_RESOURCES_FILE";
/// Environment variable that overrides the translations folder (`AppImage`).
const LOCALEDIR_ENV: &str = "TELEGRAPH_LOCALEDIR";

fn main() -> glib::ExitCode {
    // Print the version before GTK or logging start, so it works without a display.
    if env::args()
        .nth(1)
        .is_some_and(|argument| argument == "--version")
    {
        println!("{} {}", env!("CARGO_PKG_NAME"), config::VERSION);
        return glib::ExitCode::SUCCESS;
    }
    logging::init();
    init_gettext();
    register_resources();
    TelegraphApplication::new().run()
}

/// Binds the translation domain. A failure leaves the app in English, so it only logs a warning.
///
/// `setlocale` is `unsafe` in `gettext-rs` and the crate forbids `unsafe`. GTK calls
/// `setlocale(LC_ALL, "")` when it initializes, which happens before the first `gettext` call.
fn init_gettext() {
    let locale_dir = env::var_os(LOCALEDIR_ENV).unwrap_or_else(|| config::LOCALEDIR.into());
    let result = gettextrs::bindtextdomain(config::GETTEXT_PACKAGE, locale_dir)
        .and_then(|_| gettextrs::bind_textdomain_codeset(config::GETTEXT_PACKAGE, "UTF-8"))
        .and_then(|_| gettextrs::textdomain(config::GETTEXT_PACKAGE));
    if let Err(error) = result {
        tracing::warn!("cannot initialize gettext: {error}");
    }
}

/// Loads the compiled `GResource` bundle. It is a build error for the app to run without it.
fn register_resources() {
    let path = env::var_os(RESOURCES_FILE_ENV).unwrap_or_else(|| config::RESOURCES_FILE.into());
    let resources = gio::Resource::load(&path)
        .expect("internal error: the GResource bundle must exist and be valid");
    gio::resources_register(&resources);
}
