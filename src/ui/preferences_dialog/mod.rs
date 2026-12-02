// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphPreferencesDialog` widget: the settings of the application.

mod imp;

use adw::prelude::*;
use gettextrs::{gettext, ngettext};
use gtk::{gio, glib};

use crate::logging;

/// `GSettings` key that turns the debug log files on.
pub const DEBUG_LOGGING_KEY: &str = "debug-logging";

glib::wrapper! {
    /// Dialog with the settings. M10 adds more pages.
    pub struct TelegraphPreferencesDialog(ObjectSubclass<imp::TelegraphPreferencesDialog>)
        @extends adw::PreferencesDialog, adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl TelegraphPreferencesDialog {
    pub fn new() -> Self {
        glib::Object::new()
    }

    /// Asks for a folder and copies the debug log files into it.
    fn save_logs(&self) {
        let chooser = gtk::FileDialog::builder()
            .title(gettext("Save Logs"))
            .modal(true)
            .build();
        let parent = self.root().and_downcast::<gtk::Window>();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = dialog)]
            self,
            async move {
                // An error here is almost always the user who closes the chooser.
                let Ok(folder) = chooser.select_folder_future(parent.as_ref()).await else {
                    return;
                };
                let Some(path) = folder.path() else {
                    dialog.show_message(&gettext("Cannot save the logs in this folder"));
                    return;
                };
                let message = match gio::spawn_blocking(move || logging::export_logs(&path)).await {
                    Ok(Ok(0)) => gettext("There are no logs yet"),
                    Ok(Ok(count)) => saved_message(count),
                    Ok(Err(error)) => {
                        tracing::warn!("cannot save the logs: {error}");
                        gettext("Cannot save the logs in this folder")
                    }
                    Err(_) => {
                        tracing::error!("internal error: the log export thread panicked");
                        gettext("Something went wrong. Try again.")
                    }
                };
                dialog.show_message(&message);
            }
        ));
    }

    fn show_message(&self, message: &str) {
        self.add_toast(adw::Toast::new(message));
    }
}

impl Default for TelegraphPreferencesDialog {
    fn default() -> Self {
        Self::new()
    }
}

fn saved_message(count: usize) -> String {
    let plural_count = u32::try_from(count).unwrap_or(u32::MAX);
    ngettext(
        "Saved {count} log file",
        "Saved {count} log files",
        plural_count,
    )
    .replace("{count}", &count.to_string())
}
