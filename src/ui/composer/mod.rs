// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphComposer` widget: where the user writes to the open chat.

mod drafts;
mod editing;
mod imp;
mod link_preview;
mod mode;
mod replying;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::session::{Chat, Message, Session};
pub use replying::Selection;

glib::wrapper! {
    /// Shows the text input, or why the account cannot write to the chat.
    ///
    /// The signal `message-sent` tells that a message is on its way. The signal
    /// `reply-target-picked` has the ID of the message that the keyboard chose to answer.
    pub struct TelegraphComposer(ObjectSubclass<imp::TelegraphComposer>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphComposer {
    /// Writes to the chat from now on. The input starts with the draft of the chat. `None` stops the updates.
    pub fn set_chat(&self, chat: Option<(&Session, &Chat)>) {
        self.imp().set_chat(chat);
    }

    /// Loads a text message of the shown chat into the input, to change it.
    pub fn edit(&self, message: &Message) {
        self.imp().edit(message);
    }

    /// Makes the next message a reply to a message of the shown chat. A selection in the
    /// text of that message becomes the quote.
    pub fn reply(&self, message: &Message, selection: Option<Selection>) {
        self.imp().reply(message, selection);
    }
}
