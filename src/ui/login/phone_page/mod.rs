// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphLoginPhonePage` widget: country and phone number of the account.

mod imp;

use std::future::Future;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::glib;
use telegraph_core::tdlib::types::PhoneNumberInfo;
use telegraph_core::{
    Client, cursor_after_reformat, dial_code, full_phone_number, is_plausible_phone_number,
    national_part,
};

use super::country_dialog::TelegraphCountryDialog;
use super::login_view::{BusyPage, TelegraphLoginView};
use super::routing::LoginPage;
use crate::session::{Country, Session, default_country, load_countries, look_up_number};

glib::wrapper! {
    /// The first page of the login flow.
    pub struct TelegraphLoginPhonePage(ObjectSubclass<imp::TelegraphLoginPhonePage>)
        @extends adw::NavigationPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphLoginPhonePage {
    /// Creates the page and loads the country list of the session.
    pub fn new(session: &Session) -> Self {
        let page: Self = glib::Object::builder()
            .property("tag", LoginPage::Phone.tag())
            .property("title", LoginPage::Phone.title())
            .build();
        page.imp()
            .session
            .set(session.clone())
            .expect("internal error: the session is set one time");
        page.update_actions();
        page.load_countries();
        page
    }

    fn client(&self) -> Client {
        self.imp()
            .session
            .get()
            .expect("internal error: new sets the session")
            .client()
    }

    /// Returns the number with its calling code, as `TDLib` needs it.
    fn full_number(&self) -> String {
        let imp = self.imp();
        full_phone_number(&imp.calling_code.borrow(), &imp.number_row.text())
    }

    fn update_actions(&self) {
        let idle = !self.imp().busy.get();
        let plausible = is_plausible_phone_number(&self.full_number());
        self.action_set_enabled("login.next", idle && plausible);
        self.action_set_enabled("login.qr-code", idle);
    }

    fn submit(&self) {
        let client = self.client();
        let number = self.full_number();
        self.run_login_request(async move { client.set_phone_number(&number).await });
    }

    fn request_qr_code(&self) {
        let client = self.client();
        self.run_login_request(async move { client.request_qr_code_authentication().await });
    }

    fn run_login_request(
        &self,
        request: impl Future<Output = telegraph_core::Result<()>> + Send + 'static,
    ) {
        let view = self
            .ancestor(TelegraphLoginView::static_type())
            .and_downcast::<TelegraphLoginView>();
        if let Some(view) = view {
            view.run_request(self, request);
        }
    }

    /// Fills the country list and selects the country of the system locale.
    fn load_countries(&self) {
        let client = self.client();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = page)]
            self,
            async move {
                let Some(countries) = load_countries(client).await else {
                    return;
                };
                let store = &page.imp().countries;
                store.splice(0, store.n_items(), &countries);
                page.select_default_country(&countries);
            }
        ));
    }

    /// Selects the country of the locale, if the user did not select or type one.
    fn select_default_country(&self, countries: &[Country]) {
        let imp = self.imp();
        if !imp.calling_code.borrow().is_empty() || imp.number_row.text().starts_with('+') {
            return;
        }
        if let Some(country) = default_country(countries) {
            self.select_country(country);
        }
    }

    fn choose_country(&self) {
        // The first load can fail, for example without a network connection.
        if self.imp().countries.n_items() == 0 {
            self.load_countries();
        }
        let dialog = TelegraphCountryDialog::new(&self.imp().countries);
        dialog.connect_selected(glib::clone!(
            #[weak(rename_to = page)]
            self,
            move |country| {
                let number_row = &page.imp().number_row;
                // A typed `+` code would override the selection.
                if number_row.text().starts_with('+') {
                    number_row.set_text("");
                }
                page.select_country(country);
                number_row.grab_focus_without_selecting();
            }
        ));
        dialog.present(Some(self));
    }

    /// Shows the country that the user or the locale selected, and formats the number again.
    fn select_country(&self, country: &Country) {
        self.show_country(Some(country), &country.first_calling_code());
        self.update_actions();
        self.look_up_number();
    }

    fn show_country(&self, country: Option<&Country>, calling_code: &str) {
        let imp = self.imp();
        let title = country.map_or_else(
            || gettext("Choose a Country"),
            |country| format!("{} {}", country.flag(), country.name()),
        );
        imp.country_row.set_title(&title);
        imp.calling_code_label.set_label(&dial_code(calling_code));
        imp.calling_code.replace(calling_code.to_owned());
    }

    /// Asks `TDLib` for the country and the format of the typed number.
    fn look_up_number(&self) {
        let number = self.full_number();
        let Some(digits) = number.strip_prefix('+').map(str::to_owned) else {
            return;
        };
        let text = self.imp().number_row.text();
        let client = self.client();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = page)]
            self,
            async move {
                let info = look_up_number(client, digits.clone()).await;
                // The user typed more: a later request has the answer.
                if page.imp().number_row.text() != text {
                    return;
                }
                if let Some(info) = info {
                    page.apply_number_info(info, &digits);
                }
            }
        ));
    }

    /// Shows the country of the number. The field then keeps only the national part.
    fn apply_number_info(&self, info: PhoneNumberInfo, digits: &str) {
        let number_row = &self.imp().number_row;
        let old_text = number_row.text();
        let Some(country) = info.country else {
            // The typed code has no country, so the shown one is not correct.
            if old_text.starts_with('+') {
                self.show_country(None, "");
                self.update_actions();
            }
            return;
        };
        let code = info.country_calling_code;
        self.show_country(Some(&Country::from(country)), &code);
        let national = national_part(digits, &code, &info.formatted_phone_number);
        if let Some(national) = national.filter(|&national| national != old_text) {
            let position = usize::try_from(number_row.position()).unwrap_or(0);
            let new_position = cursor_after_reformat(&old_text, position, national);
            number_row.set_text(national);
            number_row.set_position(i32::try_from(new_position).unwrap_or(-1));
        }
        self.update_actions();
    }
}

impl BusyPage for TelegraphLoginPhonePage {
    fn show_busy(&self, busy: bool) {
        let imp = self.imp();
        imp.busy.set(busy);
        imp.form.set_sensitive(!busy);
        imp.next_button.set_busy(busy);
        self.update_actions();
        // An insensitive form loses the keyboard focus. Give it back after the request.
        if !busy {
            imp.number_row.grab_focus_without_selecting();
        }
    }
}
