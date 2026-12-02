// SPDX-License-Identifier: GPL-3.0-or-later

//! Information page. Task M1-08 replaces its use for the registration.

mod imp;

use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::glib;

use super::routing::LoginPage;

glib::wrapper! {
    /// Placeholder for one step of the login flow. It has no inputs.
    pub struct TelegraphLoginPlaceholderPage(ObjectSubclass<imp::TelegraphLoginPlaceholderPage>)
        @extends adw::NavigationPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphLoginPlaceholderPage {
    /// Creates the placeholder of the given page.
    pub fn new(page: LoginPage) -> Self {
        let widget: Self = glib::Object::builder()
            .property("tag", page.tag())
            .property("title", page.title())
            .build();
        let status_page = &widget.imp().status_page;
        status_page.set_title(&page.title());
        if page == LoginPage::Premium {
            status_page.set_description(Some(&gettext(
                "This phone number needs Telegram Premium to log in. Use an official Telegram app.",
            )));
        }
        widget
    }
}
