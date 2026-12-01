// SPDX-License-Identifier: GPL-3.0-or-later

//! The main window.

mod imp;

use gtk::{gio, glib};

glib::wrapper! {
    /// The main application window. It restores and saves its size.
    pub struct TelegraphWindow(ObjectSubclass<imp::TelegraphWindow>)
        @extends adw::ApplicationWindow, gtk::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

impl TelegraphWindow {
    /// Creates a window for the application.
    pub fn new(app: &crate::application::TelegraphApplication) -> Self {
        glib::Object::builder().property("application", app).build()
    }
}
