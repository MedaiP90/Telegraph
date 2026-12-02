// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphLoginEmailPage` widget: the email address for the login codes.

mod imp;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::glib;
use telegraph_core::{AuthorizationState, Error};

use super::entry::{ERROR_CLASS, show_form_busy};
use super::login_view::BusyPage;
use super::routing::LoginPage;
use crate::session::Session;

glib::wrapper! {
    /// The login step that asks for an email address.
    pub struct TelegraphLoginEmailPage(ObjectSubclass<imp::TelegraphLoginEmailPage>)
        @extends adw::NavigationPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphLoginEmailPage {
    /// Creates the page for the account of the session.
    pub fn new(session: &Session) -> Self {
        let page: Self = glib::Object::builder()
            .property("tag", LoginPage::EmailAddress.tag())
            .property("title", LoginPage::EmailAddress.title())
            .build();
        page.imp()
            .session
            .set(session.clone())
            .expect("internal error: the session is set one time");
        page.show_provider_note();
        page.update_actions();
        page
    }

    /// Tells the user to type an address when `TDLib` also permits a provider account.
    fn show_provider_note(&self) {
        let offers_provider = matches!(
            self.session().authorization_data(),
            Some(AuthorizationState::WaitEmailAddress { allow_apple, allow_google })
                if allow_apple || allow_google
        );
        self.imp().provider_note.set_visible(offers_provider);
    }

    fn session(&self) -> &Session {
        self.imp()
            .session
            .get()
            .expect("internal error: new sets the session")
    }

    fn email(&self) -> String {
        self.imp().email_row.text().trim().to_owned()
    }

    fn update_actions(&self) {
        let idle = !self.imp().busy.get();
        let plausible = is_plausible_email(&self.email());
        self.action_set_enabled("login.next", idle && plausible);
    }

    fn submit(&self) {
        let client = self.session().client();
        let email = self.email();
        self.run_login_request(async move { client.set_email_address(&email).await });
    }
}

impl BusyPage for TelegraphLoginEmailPage {
    fn show_busy(&self, busy: bool) {
        let imp = self.imp();
        imp.busy.set(busy);
        self.update_actions();
        show_form_busy(busy, &imp.form, &imp.next_button, &imp.email_row);
    }

    fn show_request_error(&self, error: &Error) {
        if *error == Error::InvalidEmail {
            self.imp().email_row.add_css_class(ERROR_CLASS);
        }
    }
}

/// Finds obvious typing errors before a request. The server does the real check.
fn is_plausible_email(email: &str) -> bool {
    if email.contains(char::is_whitespace) {
        return false;
    }
    email.split_once('@').is_some_and(|(local, domain)| {
        !local.is_empty()
            && domain
                .rsplit_once('.')
                .is_some_and(|(name, suffix)| !name.is_empty() && !suffix.is_empty())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_plausible_email_accepts_an_address() {
        for email in ["a@b.com", "first.last+tag@mail.example.org"] {
            assert!(is_plausible_email(email), "email {email:?}");
        }
    }

    #[test]
    fn is_plausible_email_rejects_a_missing_at_sign() {
        for email in ["", "example.com", "@example.com"] {
            assert!(!is_plausible_email(email), "email {email:?}");
        }
    }

    #[test]
    fn is_plausible_email_rejects_a_missing_domain_dot() {
        for email in ["a@b", "a.b@c", "a@.com", "a@b."] {
            assert!(!is_plausible_email(email), "email {email:?}");
        }
    }

    #[test]
    fn is_plausible_email_rejects_spaces() {
        for email in ["a b@c.com", "a@b .com", "a@b.com "] {
            assert!(!is_plausible_email(email), "email {email:?}");
        }
    }
}
