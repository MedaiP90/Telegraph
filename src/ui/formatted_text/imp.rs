// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphFormattedText`.

use std::cell::RefCell;

use adw::subclass::prelude::*;
use gtk::glib;
use gtk::prelude::*;
use telegraph_core::Block;

#[derive(Debug, Default)]
pub struct TelegraphFormattedText {
    /// The blocks and the spoiler state that the widgets show.
    pub(super) shown: RefCell<(Vec<Block>, bool)>,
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
