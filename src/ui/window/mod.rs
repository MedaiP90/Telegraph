// SPDX-License-Identifier: GPL-3.0-or-later

//! The main window.

mod imp;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gio, glib};

use crate::session::{AuthorizationState, Session};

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

    /// Shows the authorization state of the session.
    ///
    /// Debug label: the login screens of M1 replace it. It is not translated.
    pub fn bind_session(&self, session: &Session) {
        session
            .bind_property(
                "authorization-state",
                &*self.imp().status_page,
                "description",
            )
            .transform_to(|_, state: AuthorizationState| Some(format!("{state:?}")))
            .sync_create()
            .build();
    }
}
