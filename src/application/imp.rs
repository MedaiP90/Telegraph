// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphApplication`.

use std::cell::OnceCell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gio, glib};

use super::TelegraphApplication as Application;
use crate::session::SessionManager;
use crate::ui::preferences_dialog::{DEBUG_LOGGING_KEY, TelegraphPreferencesDialog};
use crate::ui::window::TelegraphWindow;
use crate::{config, logging};

/// Path of the metainfo file inside the `GResource` bundle.
/// Folders that have a keyboard shortcut: Ctrl+1 to Ctrl+9.
const FOLDER_SHORTCUTS: u32 = 9;

const METAINFO_PATH: &str =
    "/io/github/MedaiP90/Telegraph/io.github.MedaiP90.Telegraph.metainfo.xml";

#[derive(Debug, Default)]
pub struct TelegraphApplication {
    pub session_manager: OnceCell<SessionManager>,
    /// Lives as long as the application, so that its change handlers stay.
    pub settings: OnceCell<gio::Settings>,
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
        app.set_accels_for_action("app.preferences", &["<Ctrl>comma"]);
        app.set_accels_for_action("win.next-chat", &["<Ctrl>Tab", "<Alt>Down"]);
        app.set_accels_for_action("win.previous-chat", &["<Ctrl><Shift>Tab", "<Alt>Up"]);
        // Only a development build has this action.
        app.set_accels_for_action("win.debug-check-chat-list", &["<Ctrl><Shift>K"]);
        for (position, key) in (0..FOLDER_SHORTCUTS).zip(1..) {
            app.set_accels_for_action(
                &format!("win.show-folder(uint32 {position})"),
                &[&format!("<Ctrl>{key}")],
            );
        }

        let settings = gio::Settings::new(config::APP_ID);
        // Before the sessions start, so that the logs have the start of each client.
        apply_debug_logging(&settings);
        let session_manager = SessionManager::new();
        session_manager.load(&settings);
        self.session_manager
            .set(session_manager)
            .expect("startup runs once per process");
        settings.connect_changed(
            Some(DEBUG_LOGGING_KEY),
            glib::clone!(
                #[weak]
                app,
                move |settings, _| {
                    apply_debug_logging(settings);
                    app.session_manager().apply_log_settings();
                }
            ),
        );
        // `GSettings` reports changes only for keys that were read after the connection.
        let _ = settings.boolean(DEBUG_LOGGING_KEY);
        self.settings
            .set(settings)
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
    /// Registers the `app.quit`, `app.about`, and `app.preferences` actions.
    fn register_actions(&self) {
        let quit = gio::ActionEntry::builder("quit")
            .activate(|app: &Self, _, _| app.quit())
            .build();
        let about = gio::ActionEntry::builder("about")
            .activate(|app: &Self, _, _| app.show_about_dialog())
            .build();
        let preferences = gio::ActionEntry::builder("preferences")
            .activate(|app: &Self, _, _| {
                TelegraphPreferencesDialog::new().present(app.active_window().as_ref());
            })
            .build();
        self.add_action_entries([quit, about, preferences]);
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

/// Turns the debug log files on or off, as the setting says.
fn apply_debug_logging(settings: &gio::Settings) {
    if let Err(error) = logging::set_debug_logging(settings.boolean(DEBUG_LOGGING_KEY)) {
        tracing::warn!("cannot start the debug logs: {error}");
    }
}
