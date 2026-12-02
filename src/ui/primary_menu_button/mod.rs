// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphPrimaryMenuButton` widget: the main menu of all header bars.

mod imp;

use gtk::glib;

glib::wrapper! {
    /// Header bar button that opens the primary menu.
    pub struct TelegraphPrimaryMenuButton(ObjectSubclass<imp::TelegraphPrimaryMenuButton>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}
