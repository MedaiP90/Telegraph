// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphComposer` widget: where the user writes to the open chat.

mod imp;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::session::{Chat, Session};

glib::wrapper! {
    /// Shows the text input, or why the account cannot write to the chat.
    ///
    /// The signal `message-sent` tells that a message is on its way.
    pub struct TelegraphComposer(ObjectSubclass<imp::TelegraphComposer>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphComposer {
    /// Writes to the chat from now on. The input starts empty. `None` stops the updates.
    pub fn set_chat(&self, chat: Option<(&Session, &Chat)>) {
        self.imp().set_chat(chat);
    }
}
