// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphHistoryView` widget: the scrollable messages of one chat.

mod imp;
mod scroll;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::session::{Chat, Session};
use crate::ui::composer::Selection;
use crate::ui::selection_bar::MessageSelection;

glib::wrapper! {
    /// Lists the messages of a chat and loads more at both ends.
    ///
    /// The chat is open in `TDLib` as long as the view shows it. The actions
    /// `chat.jump-to-message` and `chat.jump-to-bottom` move the view.
    pub struct TelegraphHistoryView(ObjectSubclass<imp::TelegraphHistoryView>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphHistoryView {
    /// Shows the history of the chat. `None` drops the history, so its memory is free.
    pub fn set_chat(&self, chat: Option<(&Session, &Chat)>) {
        self.imp().set_chat(chat);
    }

    /// Returns the selected messages of the shown chat.
    pub fn message_selection(&self) -> MessageSelection {
        self.imp().message_selection.clone()
    }

    /// Returns the selected text of a message that has a row.
    pub fn selected_text(&self, message_id: i64) -> Option<Selection> {
        self.imp().row_of(message_id)?.selected_text()
    }

    /// Moves to the message that the keyboard chose to answer, and marks it.
    pub fn show_reply_target(&self, message_id: i64) {
        self.imp().show_reply_target(message_id);
    }

    /// Moves to the newest message of the chat and follows new ones.
    pub fn jump_to_bottom(&self) {
        self.imp().jump_to_bottom();
    }
}
