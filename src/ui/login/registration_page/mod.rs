// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphLoginRegistrationPage` widget: the name of a new user.

mod imp;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::glib;
use telegraph_core::{AuthorizationState, TermsOfService};

use super::entry::show_form_busy;
use super::login_view::BusyPage;
use super::routing::LoginPage;
use super::terms_dialog::TelegraphTermsDialog;
use crate::session::Session;

glib::wrapper! {
    /// The login step that creates the account of a new user.
    pub struct TelegraphLoginRegistrationPage(
        ObjectSubclass<imp::TelegraphLoginRegistrationPage>)
        @extends adw::NavigationPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphLoginRegistrationPage {
    /// Creates the page for the account of the session.
    pub fn new(session: &Session) -> Self {
        let page: Self = glib::Object::builder()
            .property("tag", LoginPage::Registration.tag())
            .property("title", LoginPage::Registration.title())
            .build();
        page.imp().session.set(session);
        page.imp().terms_label.set_visible(page.terms().is_some());
        page.update_actions();
        page
    }

    fn terms(&self) -> Option<TermsOfService> {
        match self.imp().session.get().authorization_data() {
            Some(AuthorizationState::WaitRegistration { terms }) => terms,
            _ => None,
        }
    }

    fn first_name(&self) -> String {
        self.imp().first_name_row.text().trim().to_owned()
    }

    fn update_actions(&self) {
        let idle = !self.imp().busy.get();
        let has_name = !self.first_name().is_empty();
        self.action_set_enabled("login.next", idle && has_name);
    }

    fn submit(&self) {
        // The user closed the dialog without an answer. Ask again.
        if self.needs_consent() {
            self.ask_consent();
            return;
        }
        let client = self.imp().session.get().client();
        let first_name = self.first_name();
        let last_name = self.imp().last_name_row.text().trim().to_owned();
        self.run_login_request(async move {
            client.register_user(&first_name, &last_name, false).await
        });
    }

    /// The terms need an answer before the registration.
    fn needs_consent(&self) -> bool {
        !self.imp().agreed.get() && self.terms().is_some_and(|terms| terms.show_popup)
    }

    fn show_terms(&self) {
        if let Some(terms) = self.terms() {
            self.present_dialog(&TelegraphTermsDialog::new(&terms));
        }
    }

    fn ask_consent(&self) {
        let Some(terms) = self.terms() else {
            return;
        };
        let dialog = TelegraphTermsDialog::new(&terms);
        dialog.ask_consent(
            glib::clone!(
                #[weak(rename_to = page)]
                self,
                move || page.imp().agreed.set(true)
            ),
            glib::clone!(
                #[weak(rename_to = page)]
                self,
                // The pop goes to the phone page and restarts the login (D-036).
                move || {
                    page.activate_action("navigation.pop", None)
                        .expect("internal error: the page is in a navigation view");
                }
            ),
        );
        self.present_dialog(&dialog);
    }

    fn present_dialog(&self, dialog: &TelegraphTermsDialog) {
        self.imp().terms_dialog.set(Some(dialog));
        dialog.present(Some(self));
    }
}

impl BusyPage for TelegraphLoginRegistrationPage {
    fn show_busy(&self, busy: bool) {
        let imp = self.imp();
        imp.busy.set(busy);
        self.update_actions();
        show_form_busy(busy, &imp.form, &imp.next_button, &imp.first_name_row);
    }
}
