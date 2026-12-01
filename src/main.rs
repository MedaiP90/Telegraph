// SPDX-License-Identifier: GPL-3.0-or-later

//! Telegraph application entry point.

use std::env;

use adw::prelude::*;
use gtk::{gio, glib};

mod application;
#[expect(dead_code, reason = "later tasks use the remaining constants")]
mod config;
mod ui;

use application::TelegraphApplication;

/// Environment variable that overrides the `GResource` path (`meson devenv`).
const RESOURCES_FILE_ENV: &str = "TELEGRAPH_RESOURCES_FILE";

fn main() -> glib::ExitCode {
    // TODO(M0-05): initialize gettext here.
    register_resources();
    TelegraphApplication::new().run()
}

/// Loads the compiled `GResource` bundle. It is a build error for the app to run without it.
fn register_resources() {
    let path = env::var_os(RESOURCES_FILE_ENV).unwrap_or_else(|| config::RESOURCES_FILE.into());
    let resources = gio::Resource::load(&path)
        .expect("internal error: the GResource bundle must exist and be valid");
    gio::resources_register(&resources);
}
