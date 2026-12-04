// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphComposerContextBar` widget: what the input of the composer is about.

mod imp;

use gtk::glib;
use gtk::subclass::prelude::*;

glib::wrapper! {
    /// A title, one line of a message, and a button that activates `composer.cancel`.
    pub struct TelegraphComposerContextBar(ObjectSubclass<imp::TelegraphComposerContextBar>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphComposerContextBar {
    /// Sets the texts of the bar.
    pub fn show(&self, title: &str, preview: &str) {
        self.imp().show(title, preview);
    }
}
