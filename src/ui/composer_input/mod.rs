// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphComposerInput` widget: the text field of the composer.

mod imp;

use gtk::glib;
use gtk::prelude::*;

glib::wrapper! {
    /// A text view where Enter activates `composer.send` and Shift+Enter adds a line.
    pub struct TelegraphComposerInput(ObjectSubclass<imp::TelegraphComposerInput>)
        @extends gtk::TextView, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Scrollable;
}

impl TelegraphComposerInput {
    /// Returns all the text.
    pub fn text(&self) -> String {
        let buffer = self.buffer();
        let (start, end) = buffer.bounds();
        buffer.text(&start, &end, false).into()
    }

    /// Replaces all the text.
    pub fn set_text(&self, text: &str) {
        self.buffer().set_text(text);
    }
}
