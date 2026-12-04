// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphChatPage` widget: the header and the history of one chat.

mod forward;
mod imp;
mod message_actions;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::session::Session;

glib::wrapper! {
    /// Shows the chat of the property `chat`. Without a chat, it shows a placeholder.
    ///
    /// The chat is open in `TDLib` as long as the page shows it.
    pub struct TelegraphChatPage(ObjectSubclass<imp::TelegraphChatPage>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphChatPage {
    /// Shows a short message over the history.
    pub fn show_toast(&self, message: &str) {
        self.imp().show_toast(message);
    }

    /// Sets the account of the chats. Call it before the first chat.
    pub fn set_session(&self, session: &Session) {
        self.imp().session.replace(Some(session.clone()));
    }
}
