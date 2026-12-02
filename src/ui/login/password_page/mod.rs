// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphLoginPasswordPage` widget: the two-step verification password.

mod imp;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::glib;
use telegraph_core::{AuthorizationState, Error};

use super::entry::{ERROR_CLASS, show_form_busy};
use super::login_view::BusyPage;
use super::password_recovery_dialog::TelegraphPasswordRecoveryDialog;
use super::routing::LoginPage;
use crate::session::Session;

glib::wrapper! {
    /// The login step that asks for the password of the account.
    pub struct TelegraphLoginPasswordPage(ObjectSubclass<imp::TelegraphLoginPasswordPage>)
        @extends adw::NavigationPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

/// The parts of the `WaitPassword` state that the page shows.
#[derive(Default)]
struct PasswordData {
    hint: String,
    has_recovery_email: bool,
    recovery_email_pattern: String,
}

impl TelegraphLoginPasswordPage {
    /// Creates the page for the account of the session.
    pub fn new(session: &Session) -> Self {
        let page: Self = glib::Object::builder()
            .property("tag", LoginPage::Password.tag())
            .property("title", LoginPage::Password.title())
            .build();
        page.imp()
            .session
            .set(session.clone())
            .expect("internal error: the session is set one time");
        page.refresh();
        page.update_actions();
        page
    }

    /// Shows the current data of the session. The typed password stays.
    pub fn refresh(&self) {
        let data = self.password_data();
        let imp = self.imp();
        imp.hint_label.set_visible(!data.hint.is_empty());
        let hint = gettext("Hint: {hint}").replace("{hint}", &data.hint);
        imp.hint_label.set_label(&hint);
        if let Some(dialog) = imp.recovery_dialog.upgrade() {
            dialog.show_pattern(&data.recovery_email_pattern);
        }
    }

    fn password_data(&self) -> PasswordData {
        match self.session().authorization_data() {
            Some(AuthorizationState::WaitPassword {
                hint,
                has_recovery_email,
                recovery_email_pattern,
            }) => PasswordData {
                hint: hint.0,
                has_recovery_email,
                recovery_email_pattern: recovery_email_pattern.0,
            },
            _ => PasswordData::default(),
        }
    }

    fn session(&self) -> &Session {
        self.imp()
            .session
            .get()
            .expect("internal error: new sets the session")
    }

    fn update_actions(&self) {
        let imp = self.imp();
        let idle = !imp.busy.get();
        let has_password = !imp.password_row.text().is_empty();
        self.action_set_enabled("login.next", idle && has_password);
        self.action_set_enabled("login.forgot-password", idle);
    }

    /// Sends the password. The entry does not keep it.
    fn submit(&self) {
        let client = self.session().client();
        let row = &self.imp().password_row;
        let password = row.text();
        row.set_text("");
        self.run_login_request(async move { client.check_password(&password).await });
    }

    /// Starts the recovery by email, or tells that the account has no recovery email.
    fn forgot_password(&self) {
        if !self.password_data().has_recovery_email {
            self.explain_missing_recovery_email();
            return;
        }
        let client = self.session().client();
        self.run_login_request_then(
            async move { client.request_password_recovery().await },
            Self::open_recovery_dialog,
        );
    }

    fn open_recovery_dialog(&self) {
        let dialog = TelegraphPasswordRecoveryDialog::new(self.session());
        dialog.show_pattern(&self.password_data().recovery_email_pattern);
        self.imp().recovery_dialog.set(Some(&dialog));
        dialog.present(Some(self));
    }

    fn explain_missing_recovery_email(&self) {
        let dialog = adw::AlertDialog::new(
            Some(&gettext("No Recovery Email")),
            Some(&gettext(
                "Without a recovery email, you can only reset your account from another device.",
            )),
        );
        dialog.add_response("close", &gettext("_Close"));
        dialog.present(Some(self));
    }
}

impl BusyPage for TelegraphLoginPasswordPage {
    fn show_busy(&self, busy: bool) {
        let imp = self.imp();
        imp.busy.set(busy);
        self.update_actions();
        let row = imp.password_row.upcast_ref::<adw::EntryRow>();
        show_form_busy(busy, &imp.form, &imp.next_button, row);
    }

    fn show_request_error(&self, error: &Error) {
        if *error == Error::InvalidPassword {
            self.imp().password_row.add_css_class(ERROR_CLASS);
        }
    }
}
