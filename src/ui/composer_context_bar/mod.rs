// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphComposerContextBar` widget: what the input of the composer is about.

mod imp;

use gtk::subclass::prelude::*;
use gtk::{gio, glib};

glib::wrapper! {
    /// A title, one line of text, and a button that activates `composer.cancel` or opens a
    /// menu.
    pub struct TelegraphComposerContextBar(ObjectSubclass<imp::TelegraphComposerContextBar>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphComposerContextBar {
    /// Sets the texts of the bar.
    pub fn show(&self, title: &str, preview: &str) {
        self.imp().show(title, preview);
    }

    /// Shows a button with the menu in place of the cancel button.
    pub fn set_menu(&self, menu: &gio::MenuModel) {
        self.imp().set_menu(menu);
    }
}
