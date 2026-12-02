// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphLoadingPage` widget: a spinner for the states without user input.

mod imp;

use gtk::glib;

use super::routing::LoginPage;

glib::wrapper! {
    /// Page that shows while `TDLib` works.
    pub struct TelegraphLoadingPage(ObjectSubclass<imp::TelegraphLoadingPage>)
        @extends adw::NavigationPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphLoadingPage {
    pub fn new() -> Self {
        glib::Object::builder()
            .property("tag", LoginPage::Loading.tag())
            .property("title", LoginPage::Loading.title())
            .build()
    }
}
