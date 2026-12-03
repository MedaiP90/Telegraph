// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphUnreadSeparatorRow` widget: the bar above the first unread message.

mod imp;

use gtk::glib;

glib::wrapper! {
    /// A message row shows it above its message. Its text does not change.
    pub struct TelegraphUnreadSeparatorRow(ObjectSubclass<imp::TelegraphUnreadSeparatorRow>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}
