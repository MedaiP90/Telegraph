// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphChatRow` widget: one chat of a chat list.

mod content;
mod imp;
mod menu;
mod time;

pub use content::{Marks, chat_marks, chat_title, is_saved_messages, peer_user, unread_badge};
pub use menu::{ACTION_GROUP, ChatAction, FOREVER_SECONDS, member_status};
pub use time::{clock_time, day_number, message_time};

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

    /// Opens the menu of the chat, for the keyboard.
    pub fn popup_menu(&self) {
        self.imp().popup_menu(None);
    }

    /// Stops following the chat.
    pub fn unbind(&self) {
        self.imp().unbind();
    }
}
