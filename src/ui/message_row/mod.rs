// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphMessageRow` widget: one message of the history with its avatar.

mod content;
mod headers;
mod imp;
mod reply_gestures;
mod side_layout;

pub(super) use content::{accent_class, sender_name};
use gtk::glib;
use gtk::subclass::prelude::*;

use crate::session::{Chat, Message, Session};
use crate::ui::composer::Selection;
use crate::ui::selection_bar::MessageSelection;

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
    pub fn bind(
        &self,
        session: &Session,
        chat: &Chat,
        message: &Message,
        selection: &MessageSelection,
    ) {
        self.imp().bind(session, chat, message, selection);
    }

    /// Returns the bound message.
    pub fn message(&self) -> Option<Message> {
        self.imp().bound_message()
    }

    /// Returns the text that the user selected in the message.
    pub fn selected_text(&self) -> Option<Selection> {
        self.imp().bubble.selected_text()
    }

    /// Returns the part of the row that shows the message itself.
    pub fn message_area(&self) -> gtk::Box {
        self.imp().message_area.get()
    }

    /// Returns the ID and the text widget of the sponsored message below the message.
    pub fn sponsored_text(&self) -> Option<(i64, gtk::Widget)> {
        self.imp().sponsored_text()
    }

    /// Shows the current values again, for example after a change of the selection.
    pub fn refresh(&self) {
        self.imp().refresh();
    }

    /// Stops following the message.
    pub fn unbind(&self) {
        self.imp().unbind();
    }
}
