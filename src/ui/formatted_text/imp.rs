// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphFormattedText`.

use std::cell::{Cell, RefCell};

use adw::subclass::prelude::*;
use gtk::glib;
use gtk::prelude::*;
use telegraph_core::Block;

use super::quote::Quote;

#[derive(Debug, Default)]
pub struct TelegraphFormattedText {
    /// The chat does not let the user copy the text.
    pub(super) is_protected: Cell<bool>,
    /// The blocks and the spoiler state that the widgets show.
    pub(super) shown: RefCell<(Vec<Block>, bool)>,
    /// In the order of the text.
    pub(super) expandable_quotes: RefCell<Vec<Quote>>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphFormattedText {
    const NAME: &'static str = "TelegraphFormattedText";
    type Type = super::TelegraphFormattedText;
    type ParentType = gtk::Box;
}

impl ObjectImpl for TelegraphFormattedText {
    fn constructed(&self) {
        self.parent_constructed();
        let text = self.obj();
        text.set_orientation(gtk::Orientation::Vertical);
        text.set_spacing(4);
    }
}

impl WidgetImpl for TelegraphFormattedText {}
impl BoxImpl for TelegraphFormattedText {}
