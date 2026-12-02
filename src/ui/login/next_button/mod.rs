// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphNextButton` widget: the primary button of the login pages.

mod imp;

use gtk::glib;

glib::wrapper! {
    /// "Next" button. It shows a spinner while its `busy` property is true.
    pub struct TelegraphNextButton(ObjectSubclass<imp::TelegraphNextButton>)
        @extends gtk::Button, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable, gtk::ConstraintTarget;
}
