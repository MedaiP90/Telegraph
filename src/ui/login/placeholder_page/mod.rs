// SPDX-License-Identifier: GPL-3.0-or-later

//! Temporary login page with at most one entry. Tasks M1-03 to M1-08 replace it.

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
            entry.set_visible(true);
        }
    }

    /// Moves the keyboard focus to the entry of the page.
    fn focus_entry(&self) {
        if let Some(entry) = self.entry() {
            entry.grab_focus();
        }
    }

    /// Returns the entry of the page, if the page has one.
    fn entry(&self) -> Option<adw::EntryRow> {
        let imp = self.imp();
        match imp.page.get()? {
            LoginPage::Phone | LoginPage::Code => Some(imp.entry_row.get()),
            LoginPage::Password => Some(imp.password_row.get().upcast()),
            _ => None,
        }
    }

    /// Sends the text of the entry to `TDLib`.
    fn submit(&self) {
        let (Some(&page), Some(entry), Some(view)) = (
            self.imp().page.get(),
            self.entry(),
            self.ancestor(TelegraphLoginView::static_type())
                .and_downcast::<TelegraphLoginView>(),
        ) else {
            return;
        };
        let Some(session) = view.session() else {
            return;
        };
        let client = session.client();
        let text = entry.text();
        view.run_request(self, async move {
            match page {
                LoginPage::Phone => client.set_phone_number(&text).await,
                LoginPage::Code => client.check_code(&text).await,
                LoginPage::Password => client.check_password(&text).await,
                // The other pages have no entry.
                _ => Ok(()),
            }
        });
    }
}

impl BusyPage for TelegraphLoginPlaceholderPage {
    fn show_busy(&self, busy: bool) {
        self.set_busy(busy);
    }
}
