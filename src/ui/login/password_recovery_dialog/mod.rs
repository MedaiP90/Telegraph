// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphPasswordRecoveryDialog` widget: a new password with an email code.

mod imp;
mod validation;

use std::future::Future;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::glib;
use telegraph_core::Error;

use self::validation::{NewPassword, check_new_password};
use super::entry::{ERROR_CLASS, reject_code};
use super::request::run_on_runtime;
use crate::session::Session;

/// Name of the stack child that takes the code.
const CODE_STEP: &str = "code";
/// Name of the stack child that takes the new password.
const PASSWORD_STEP: &str = "password";

glib::wrapper! {
    /// Dialog to recover the password: first the code, then the new password.
    pub struct TelegraphPasswordRecoveryDialog(
        ObjectSubclass<imp::TelegraphPasswordRecoveryDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl TelegraphPasswordRecoveryDialog {
    /// Creates the dialog. `TDLib` must already have sent the recovery code.
    pub fn new(session: &Session) -> Self {
        let dialog: Self = glib::Object::new();
        dialog
            .imp()
            .session
            .set(session.clone())
            .expect("internal error: the session is set one time");
        dialog.update_actions();
        dialog
    }

    /// Tells where the code went. `pattern` is empty until `TDLib` knows the address.
    pub fn show_pattern(&self, pattern: &str) {
        let text = if pattern.is_empty() {
            gettext("We sent a code to your recovery email address.")
        } else {
            gettext("We sent a code to {pattern}.").replace("{pattern}", pattern)
        };
        self.imp().code_label.set_label(&text);
    }

    fn session(&self) -> &Session {
        self.imp()
            .session
            .get()
            .expect("internal error: new sets the session")
    }

    fn new_password_check(&self) -> NewPassword {
        let imp = self.imp();
        check_new_password(&imp.password_row.text(), &imp.repeat_row.text())
    }

    fn update_actions(&self) {
        let imp = self.imp();
        let idle = !imp.busy.get();
        let has_code = !imp.code_row.text().is_empty();
        let check = self.new_password_check();
        imp.mismatch_label
            .set_visible(check == NewPassword::Mismatch);
        self.action_set_enabled("recovery.check-code", idle && has_code);
        self.action_set_enabled("recovery.recover", idle && check == NewPassword::Valid);
    }

    fn check_code(&self) {
        let client = self.session().client();
        let code = self.imp().code_row.text();
        self.run(
            async move { client.check_password_recovery_code(&code).await },
            Self::show_password_step,
        );
    }

    fn show_password_step(&self) {
        let imp = self.imp();
        imp.stack.set_visible_child_name(PASSWORD_STEP);
        imp.password_row.grab_focus();
    }

    /// Sends the new password. The entries do not keep it.
    fn recover(&self) {
        let client = self.session().client();
        let imp = self.imp();
        let code = imp.code_row.text();
        let password = imp.password_row.text();
        let hint = imp.hint_row.text();
        imp.password_row.set_text("");
        imp.repeat_row.set_text("");
        self.run(
            async move { client.recover_password(&code, &password, &hint).await },
            |dialog| {
                dialog.close();
            },
        );
    }

    /// Runs a request of the dialog. The dialog is busy while the request runs.
    fn run(
        &self,
        request: impl Future<Output = telegraph_core::Result<()>> + Send + 'static,
        on_success: impl FnOnce(&Self) + 'static,
    ) {
        self.show_busy(true);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = dialog)]
            self,
            async move {
                let result = run_on_runtime(request).await;
                dialog.show_busy(false);
                match result {
                    Ok(()) => on_success(&dialog),
                    Err(failure) => {
                        if failure.error == Some(Error::InvalidCode) {
                            dialog.show_wrong_code();
                        }
                        let toast = adw::Toast::new(&failure.message);
                        dialog.imp().toast_overlay.add_toast(toast);
                    }
                }
            }
        ));
    }

    fn show_busy(&self, busy: bool) {
        let imp = self.imp();
        imp.busy.set(busy);
        imp.stack.set_sensitive(!busy);
        imp.code_button.set_busy(busy);
        imp.password_button.set_busy(busy);
        self.update_actions();
        // An insensitive form loses the keyboard focus. Give it back after the request.
        if !busy {
            if imp.stack.visible_child_name().as_deref() == Some(CODE_STEP) {
                imp.code_row.grab_focus_without_selecting();
            } else {
                imp.password_row.grab_focus_without_selecting();
            }
        }
    }

    fn show_wrong_code(&self) {
        let imp = self.imp();
        imp.stack.set_visible_child_name(CODE_STEP);
        reject_code(&imp.code_row);
        imp.code_row.grab_focus();
    }

    /// Empties the entries that hold secrets.
    fn clear_secrets(&self) {
        let imp = self.imp();
        imp.code_row.set_text("");
        imp.password_row.set_text("");
        imp.repeat_row.set_text("");
    }

    fn on_code_edited(&self) {
        let code_row = &self.imp().code_row;
        if !code_row.text().is_empty() {
            code_row.remove_css_class(ERROR_CLASS);
        }
        self.update_actions();
    }
}
