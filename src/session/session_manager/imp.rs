// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `SessionManager`.

use std::cell::RefCell;

use gtk::gio;
use gtk::glib;
use gtk::glib::prelude::*;
use gtk::glib::subclass::prelude::*;

use crate::session::Session;

#[derive(Debug, glib::Properties)]
#[properties(wrapper_type = super::SessionManager)]
pub struct SessionManager {
    sessions: gio::ListStore,
    /// The account that the window shows. M10 adds the switcher.
    #[property(get)]
    active_session: RefCell<Option<Session>>,
}

impl Default for SessionManager {
    fn default() -> Self {
        Self {
            sessions: gio::ListStore::new::<Session>(),
            active_session: RefCell::default(),
        }
    }
}

#[glib::object_subclass]
impl ObjectSubclass for SessionManager {
    const NAME: &'static str = "TelegraphSessionManager";
    type Type = super::SessionManager;
}

#[glib::derived_properties]
impl ObjectImpl for SessionManager {}

impl SessionManager {
    pub(super) fn sessions(&self) -> &gio::ListStore {
        &self.sessions
    }

    pub(super) fn set_active_session(&self, session: Option<Session>) {
        self.active_session.replace(session);
        self.obj().notify_active_session();
    }
}
