// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphApplication` type: actions, shortcuts, and window lifecycle.

mod imp;

use gtk::{gio, glib};

use crate::config;

glib::wrapper! {
    /// The Telegraph application. It owns the app-wide actions.
    pub struct TelegraphApplication(ObjectSubclass<imp::TelegraphApplication>)
        @extends adw::Application, gtk::Application, gio::Application,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl TelegraphApplication {
    /// Resource base path. The development ID uses the same path.
    const RESOURCE_BASE_PATH: &'static str = "/io/github/MedaiP90/Telegraph";

    /// Creates the application with the profile application ID.
    pub fn new() -> Self {
        glib::Object::builder()
            .property("application-id", config::APP_ID)
            .property("resource-base-path", Self::RESOURCE_BASE_PATH)
            .build()
    }
}

impl Default for TelegraphApplication {
    fn default() -> Self {
        Self::new()
    }
}
