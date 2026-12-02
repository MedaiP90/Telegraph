// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphLoginEmailCodePage` widget: the login code from an email.

mod imp;
mod text;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::glib;
use telegraph_core::{AuthorizationState, EmailReset, Error};

use self::text::reset_wait_label;
use super::code_page::CodeInput;
use super::entry::{ERROR_CLASS, clean_code, reject_code, show_form_busy};
use super::login_view::BusyPage;
use super::routing::LoginPage;
use crate::session::Session;

glib::wrapper! {
    /// The login step that checks the code that Telegram sent by email.
    pub struct TelegraphLoginEmailCodePage(ObjectSubclass<imp::TelegraphLoginEmailCodePage>)
        @extends adw::NavigationPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphLoginEmailCodePage {
    /// Creates the page and shows the code that the session waits for.
    pub fn new(session: &Session) -> Self {
        let page: Self = glib::Object::builder()
            .property("tag", LoginPage::EmailCode.tag())
            .property("title", LoginPage::EmailCode.title())
            .build();
        page.imp()
            .session
            .set(session.clone())
            .expect("internal error: the session is set one time");
        page.refresh();
        page
    }

    /// Shows the current data of the session. Call it again when `TDLib` sends new data.
    pub fn refresh(&self) {
        let Some(AuthorizationState::WaitEmailCode {
            pattern,
            code_length,
            reset,
        }) = self.session().authorization_data()
        else {
            return;
        };
        let imp = self.imp();
        imp.input.set(CodeInput::digits(code_length));

        let subtitle = gettext("We sent a code to {pattern}.").replace("{pattern}", &pattern.0);
        // The description of a status page is markup, and the data comes from the server.
        imp.status_page
            .set_description(Some(&glib::markup_escape_text(&subtitle)));

        imp.code_row.set_text("");
        imp.code_row.remove_css_class(ERROR_CLASS);
        self.show_reset(reset);
        self.update_actions();
    }

    fn show_reset(&self, reset: Option<EmailReset>) {
        let imp = self.imp();
        imp.reset_box.set_visible(reset.is_some());
        let wait = reset.and_then(reset_wait_label);
        imp.reset_label.set_visible(wait.is_some());
        imp.reset_label.set_label(&wait.unwrap_or_default());
    }

    fn session(&self) -> &Session {
        self.imp()
            .session
            .get()
            .expect("internal error: new sets the session")
    }

    /// Cleans the typed text and sends the code when it has all its digits.
    fn check_input(&self) {
        let imp = self.imp();
        let input = imp.input.get();
        let Some(is_complete) = clean_code(&imp.code_row, input) else {
            return;
        };
        self.update_actions();
        if is_complete {
            // The action is disabled while a request runs, so one code goes out one time.
            let _ = self.activate_action("login.next", None);
        }
    }

    fn update_actions(&self) {
        let imp = self.imp();
        let idle = !imp.busy.get();
        let has_code = !imp.code_row.text().is_empty();
        self.action_set_enabled("login.next", idle && has_code);
        self.action_set_enabled("login.reset-email", idle);
    }

    fn submit(&self) {
        let client = self.session().client();
        let code = self.imp().code_row.text();
        self.run_login_request(async move { client.check_email_code(&code).await });
    }

    fn reset_email(&self) {
        let client = self.session().client();
        self.run_login_request(async move { client.reset_email_address().await });
    }
}

impl BusyPage for TelegraphLoginEmailCodePage {
    fn show_busy(&self, busy: bool) {
        let imp = self.imp();
        imp.busy.set(busy);
        self.update_actions();
        show_form_busy(busy, &imp.form, &imp.next_button, &imp.code_row);
    }

    fn show_request_error(&self, error: &Error) {
        if *error == Error::InvalidCode {
            reject_code(&self.imp().code_row);
        }
    }
}
