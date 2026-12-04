// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphComposerInput` widget: the text field of the composer.

mod clipboard;
mod format;
mod imp;
mod tags;
mod touch_toolbar;

pub use clipboard::set_clipboard;

use gtk::glib;
use gtk::prelude::*;
use telegraph_core::ComposerDocument;

glib::wrapper! {
    /// A text view with formats. Enter activates `composer.send` and Shift+Enter adds a line.
    pub struct TelegraphComposerInput(ObjectSubclass<imp::TelegraphComposerInput>)
        @extends gtk::TextView, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Scrollable;
}

impl TelegraphComposerInput {
    /// Returns all the text without formats.
    pub fn text(&self) -> String {
        let buffer = self.buffer();
        let (start, end) = buffer.bounds();
        buffer.text(&start, &end, false).into()
    }

    /// Replaces all the text. The new text has no formats.
    pub fn set_text(&self, text: &str) {
        self.buffer().set_text(text);
    }

    /// Returns all the text and its formats.
    pub fn document(&self) -> ComposerDocument {
        let buffer = self.buffer();
        let (start, end) = buffer.bounds();
        tags::read(&buffer, &start, &end)
    }

    /// Replaces all the text and its formats.
    pub fn set_document(&self, document: &ComposerDocument) {
        self.set_text("");
        tags::insert_at_cursor(self.upcast_ref(), document);
    }
}
