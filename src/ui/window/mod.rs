// SPDX-License-Identifier: GPL-3.0-or-later

//! The main window.

mod imp;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gio, glib};

use crate::session::{AuthorizationState, Session};
use crate::ui::proxy_dialog::TelegraphProxyDialog;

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

    /// Shows the login flow of the session, or the main view when it is logged in.
    pub fn bind_session(&self, session: &Session) {
        let imp = self.imp();
        imp.login_view.set_session(Some(session));
        session
            .bind_property(
                "authorization-state",
                &*imp.main_stack,
                "visible-child-name",
            )
            .transform_to(|_, state: AuthorizationState| Some(stack_child(state).to_owned()))
            .sync_create()
            .build();
    }

    /// Opens the proxy dialog for the account of the login view.
    fn show_proxy_settings(&self) {
        if let Some(session) = self.imp().login_view.session() {
            TelegraphProxyDialog::new(&session).present(Some(self));
        }
    }
}

/// Returns the name of the window stack child that shows the state.
fn stack_child(state: AuthorizationState) -> &'static str {
    if state == AuthorizationState::Ready {
        "main"
    } else {
        "login"
    }
}
