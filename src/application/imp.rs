// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphApplication`.

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gio, glib};

use super::TelegraphApplication as Application;
use crate::config;
use crate::ui::window::TelegraphWindow;

/// Path of the metainfo file inside the `GResource` bundle.
const METAINFO_PATH: &str =
    "/io/github/MedaiP90/Telegraph/io.github.MedaiP90.Telegraph.metainfo.xml";

#[derive(Debug, Default)]
pub struct TelegraphApplication;

#[glib::object_subclass]
impl ObjectSubclass for TelegraphApplication {
    const NAME: &'static str = "TelegraphApplication";
    type Type = super::TelegraphApplication;
    type ParentType = adw::Application;
}

impl ObjectImpl for TelegraphApplication {}

impl ApplicationImpl for TelegraphApplication {
    fn startup(&self) {
        self.parent_startup();
        let app = self.obj();
        app.register_actions();
        app.set_accels_for_action("app.quit", &["<Ctrl>q"]);
        app.set_accels_for_action("win.close", &["<Ctrl>w"]);
    }

    fn activate(&self) {
        self.parent_activate();
        let app = self.obj();
        let window = app
            .active_window()
            .unwrap_or_else(|| TelegraphWindow::new(&app).upcast());
        window.present();
    }
}

impl GtkApplicationImpl for TelegraphApplication {}
impl AdwApplicationImpl for TelegraphApplication {}

impl Application {
    /// Registers the `app.quit` and `app.about` actions.
    fn register_actions(&self) {
        let quit = gio::ActionEntry::builder("quit")
            .activate(|app: &Self, _, _| app.quit())
            .build();
        let about = gio::ActionEntry::builder("about")
            .activate(|app: &Self, _, _| app.show_about_dialog())
            .build();
        self.add_action_entries([quit, about]);
    }

    /// Shows the About dialog. The metainfo file gives the content.
    fn show_about_dialog(&self) {
        let dialog = adw::AboutDialog::from_appdata(METAINFO_PATH, None);
        // The metainfo ID is the default ID. The development profile has another icon name.
        dialog.set_application_icon(config::APP_ID);
        dialog.set_version(config::VERSION);
        dialog.present(self.active_window().as_ref());
    }
}
