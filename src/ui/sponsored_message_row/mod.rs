// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphSponsoredMessageRow` widget: one official sponsored message.
//!
//! Do not add code that hides it or makes it hard to see (D-027).

mod imp;
mod report;

use gtk::glib;
use gtk::subclass::prelude::*;
use telegraph_core::SponsoredData;

use crate::session::Session;

glib::wrapper! {
    /// Shows a sponsored message with its button and its menu. It reports the clicks.
    /// The history view reports the views.
    pub struct TelegraphSponsoredMessageRow(ObjectSubclass<imp::TelegraphSponsoredMessageRow>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphSponsoredMessageRow {
    /// Shows the sponsored message of the chat. Returns what a screen reader reads.
    pub fn show(&self, session: &Session, chat_id: i64, data: &SponsoredData) -> String {
        self.imp().show(session, chat_id, data)
    }

    /// Returns the message ID and the widget with the entire text.
    pub fn text_area(&self) -> Option<(i64, gtk::Widget)> {
        self.imp().text_area()
    }
}
