// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphChatHeader` widget: the title of the open chat.

mod imp;
mod text;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::session::{Chat, Session};

glib::wrapper! {
    /// Shows the avatar, the name, and the live status of a chat.
    pub struct TelegraphChatHeader(ObjectSubclass<imp::TelegraphChatHeader>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphChatHeader {
    /// Shows the chat and follows its changes. `None` stops the updates.
    pub fn set_chat(&self, chat: Option<(&Session, &Chat)>) {
        self.imp().set_chat(chat);
    }
}
