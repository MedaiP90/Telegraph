// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphAvatar` widget: the picture of a user or chat.

mod content;
mod imp;

use gtk::glib;

glib::wrapper! {
    /// Shows the photo of a `User` or `Chat`, or its initials while there is no photo.
    ///
    /// Set the `session` and `item` properties. The order is not important.
    pub struct TelegraphAvatar(ObjectSubclass<imp::TelegraphAvatar>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}
