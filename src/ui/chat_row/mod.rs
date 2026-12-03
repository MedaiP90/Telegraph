// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphChatRow` widget: one chat of a chat list.

mod content;
mod imp;
mod time;

pub use time::day_number;

use adw::subclass::prelude::*;
use gtk::glib;
use telegraph_core::ChatListId;

use crate::session::{Chat, Session};

glib::wrapper! {
    /// Shows one chat. A list view uses it again for other chats: `bind` and `unbind` it.
    ///
    /// `accessible-text` is the label for the list item. `avatar-size` is in pixels.
    pub struct TelegraphChatRow(ObjectSubclass<imp::TelegraphChatRow>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphChatRow {
    /// Creates an empty row for the chats of one list.
    pub fn new(list: ChatListId) -> Self {
        let row: Self = glib::Object::new();
        row.imp().list.set(Some(list));
        row
    }

    /// Shows the chat and follows its changes.
    pub fn bind(&self, session: &Session, chat: &Chat) {
        self.imp().bind(session, chat);
    }

    /// Stops following the chat.
    pub fn unbind(&self) {
        self.imp().unbind();
    }
}
