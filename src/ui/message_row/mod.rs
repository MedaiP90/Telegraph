// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphMessageRow` widget: one message of the history with its avatar.

mod content;
mod headers;
mod imp;
mod side_layout;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::session::{Chat, Message, Session};

glib::wrapper! {
    /// Shows one message. A list view uses it again for other messages: `bind` and
    /// `unbind` it.
    ///
    /// `accessible-text` is the label for the list item.
    pub struct TelegraphMessageRow(ObjectSubclass<imp::TelegraphMessageRow>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphMessageRow {
    /// Shows the message of the chat and follows its changes.
    pub fn bind(&self, session: &Session, chat: &Chat, message: &Message) {
        self.imp().bind(session, chat, message);
    }

    /// Returns the bound message.
    pub fn message(&self) -> Option<Message> {
        self.imp().bound_message()
    }

    /// Stops following the message.
    pub fn unbind(&self) {
        self.imp().unbind();
    }
}
