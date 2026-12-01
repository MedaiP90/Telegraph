// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphApplication`.

use std::cell::OnceCell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gio, glib};

use super::TelegraphApplication as Application;
use crate::config;
use crate::session::SessionManager;
use crate::ui::window::TelegraphWindow;

/// Path of the metainfo file inside the `GResource` bundle.
const METAINFO_PATH: &str =
    "/io/github/MedaiP90/Telegraph/io.github.MedaiP90.Telegraph.metainfo.xml";

#[derive(Debug, Default)]
pub struct TelegraphApplication {
    pub session_manager: OnceCell<SessionManager>,
}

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

        let session_manager = SessionManager::new();
        session_manager.load(&gio::Settings::new(config::APP_ID));
        self.session_manager
            .set(session_manager)
            .expect("startup runs once per process");
    }

    fn shutdown(&self) {
        // The window is closed. The loop runs until TDLib reports that each client is closed.
        if let Some(session_manager) = self.session_manager.get() {
            glib::MainContext::default().block_on(session_manager.close_all());
        }
        self.parent_shutdown();
    }

    fn activate(&self) {
        self.parent_activate();
        let app = self.obj();
        let window = app.active_window().unwrap_or_else(|| {
            let window = TelegraphWindow::new(&app);
            if let Some(session) = app.session_manager().active_session() {
                window.bind_session(&session);
            }
            window.upcast()
        });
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
