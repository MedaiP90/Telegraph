// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphSelectionBar` widget: the header of the selection mode.

mod imp;
mod selection;

use gtk::glib;
use gtk::subclass::prelude::*;

pub use selection::MessageSelection;

glib::wrapper! {
    /// Shows the number of selected messages and their actions. It activates
    /// `message.cancel-selection`, `message.copy-selection`, and `message.delete-selection`.
    pub struct TelegraphSelectionBar(ObjectSubclass<imp::TelegraphSelectionBar>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphSelectionBar {
    pub fn set_count(&self, count: usize) {
        self.imp().set_count(count);
    }
}
