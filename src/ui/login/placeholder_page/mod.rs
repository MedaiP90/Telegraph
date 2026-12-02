// SPDX-License-Identifier: GPL-3.0-or-later

//! Temporary login page with at most one entry. Tasks M1-05 to M1-08 replace it.

mod imp;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::glib;

use super::login_view::{BusyPage, TelegraphLoginView};
use super::routing::LoginPage;

glib::wrapper! {
    /// Placeholder for one step of the login flow. It has a `busy` property.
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
        widget.set_page(page);
        widget
    }

    /// Shows the title and the entry that the page needs.
    fn set_page(&self, page: LoginPage) {
        let imp = self.imp();
        imp.page
            .set(page)
            .expect("internal error: the page is set one time");
        imp.status_page.set_title(&page.title());
        if page == LoginPage::Premium {
            imp.status_page.set_description(Some(&gettext(
                "This phone number needs Telegram Premium to log in. Use an official Telegram app.",
            )));
        }
        let entry = self.entry();
        imp.form.set_visible(entry.is_some());
        if let Some(entry) = entry {
            entry.set_title(&page.title());
        }
    }

    /// Moves the keyboard focus to the entry of the page.
    fn focus_entry(&self) {
        if let Some(entry) = self.entry() {
            entry.grab_focus();
        }
    }

    /// Returns the entry of the page, if the page has one.
    fn entry(&self) -> Option<adw::PasswordEntryRow> {
        let imp = self.imp();
        (imp.page.get() == Some(&LoginPage::Password)).then(|| imp.password_row.get())
    }

    /// Sends the password to `TDLib`.
    fn submit(&self) {
        let session = self
            .ancestor(TelegraphLoginView::static_type())
            .and_downcast::<TelegraphLoginView>()
            .and_then(|view| view.session());
        let (Some(entry), Some(session)) = (self.entry(), session) else {
            return;
        };
        let client = session.client();
        let password = entry.text();
        self.run_login_request(async move { client.check_password(&password).await });
    }
}

impl BusyPage for TelegraphLoginPlaceholderPage {
    fn show_busy(&self, busy: bool) {
        self.set_busy(busy);
    }
}
