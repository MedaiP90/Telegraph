// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphServiceMessageRow` widget: the sentence of a service message.

mod imp;

use gtk::glib;
use gtk::subclass::prelude::*;

glib::wrapper! {
    /// A message row shows it in place of the bubble.
    pub struct TelegraphServiceMessageRow(ObjectSubclass<imp::TelegraphServiceMessageRow>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphServiceMessageRow {
    /// Shows the sentence. It is plain text.
    pub fn set_text(&self, text: &str) {
        self.imp().label.set_label(text);
    }
}
