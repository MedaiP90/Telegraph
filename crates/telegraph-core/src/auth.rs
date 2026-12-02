// SPDX-License-Identifier: GPL-3.0-or-later

//! The requests of the login flow and the log out request.
//!
//! The arguments are secrets. Do not log them.

use tdlib_rs::enums::{EmailAddressAuthentication, ResendCodeReason};
use tdlib_rs::functions;
use tdlib_rs::types::{EmailAddressAuthenticationCode, PhoneNumberAuthenticationSettings};

use crate::client::Client;
use crate::error::{Error, Result};

impl Client {
    /// Sends the phone number of the account. `TDLib` then sends a login code.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the phone number.
    pub async fn set_phone_number(&self, phone: &str) -> Result<()> {
        let settings = Some(phone_number_settings());
        functions::set_authentication_phone_number(phone.to_owned(), settings, self.id())
            .await
            .map_err(Error::from)
    }

    /// Asks for a new login code.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` cannot send the code again.
    pub async fn resend_code(&self) -> Result<()> {
        let reason = Some(ResendCodeReason::UserRequest);
        functions::resend_authentication_code(reason, self.id())
            .await
            .map_err(Error::from)
    }

    /// Checks the login code.
    ///
    /// # Errors
    ///
    /// Returns an error if the code is wrong or expired.
    pub async fn check_code(&self, code: &str) -> Result<()> {
        functions::check_authentication_code(code.to_owned(), self.id())
            .await
            .map_err(Error::from)
    }

    /// Sends the email address of the account. `TDLib` then sends a code to it.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the address.
    pub async fn set_email_address(&self, email: &str) -> Result<()> {
        functions::set_authentication_email_address(email.to_owned(), self.id())
            .await
            .map_err(Error::from)
    }

    /// Checks the code from the email.
    ///
    /// # Errors
    ///
    /// Returns an error if the code is wrong or expired.
    pub async fn check_email_code(&self, code: &str) -> Result<()> {
        let code = EmailAddressAuthentication::Code(EmailAddressAuthenticationCode {
            code: code.to_owned(),
        });
        functions::check_authentication_email_code(code, self.id())
            .await
            .map_err(Error::from)
    }

    /// Resets the email address when the user cannot read its code.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` does not permit the reset.
    pub async fn reset_email_address(&self) -> Result<()> {
        functions::reset_authentication_email_address(self.id())
            .await
            .map_err(Error::from)
    }

    /// Checks the two-step verification password.
    ///
    /// # Errors
    ///
    /// Returns an error if the password is wrong.
    pub async fn check_password(&self, password: &str) -> Result<()> {
        functions::check_authentication_password(password.to_owned(), self.id())
            .await
            .map_err(Error::from)
    }

    /// Asks for a password recovery code at the recovery email address.
    ///
    /// # Errors
    ///
    /// Returns an error if the account cannot recover the password by email.
    pub async fn request_password_recovery(&self) -> Result<()> {
        functions::request_authentication_password_recovery(self.id())
            .await
            .map_err(Error::from)
    }

    /// Checks a password recovery code before the user enters a new password.
    ///
    /// # Errors
    ///
    /// Returns an error if the code is wrong or expired.
    pub async fn check_password_recovery_code(&self, code: &str) -> Result<()> {
        functions::check_authentication_password_recovery_code(code.to_owned(), self.id())
            .await
            .map_err(Error::from)
    }

    /// Sets a new password with a recovery code.
    ///
    /// # Errors
    ///
    /// Returns an error if the code or the new password is not valid.
    pub async fn recover_password(
        &self,
        code: &str,
        new_password: &str,
        new_hint: &str,
    ) -> Result<()> {
        functions::recover_authentication_password(
            code.to_owned(),
            new_password.to_owned(),
            new_hint.to_owned(),
            self.id(),
        )
        .await
        .map_err(Error::from)
    }

    /// Changes to the QR code login. The state then gives the link for the code.
    ///
    /// # Errors
    ///
    /// Returns an error if the current state does not permit the QR code login.
    pub async fn request_qr_code_authentication(&self) -> Result<()> {
        // No user is logged in on this client, so there are no other user IDs.
        functions::request_qr_code_authentication(Vec::new(), self.id())
            .await
            .map_err(Error::from)
    }

    /// Creates the account of a new user.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the name.
    pub async fn register_user(
        &self,
        first_name: &str,
        last_name: &str,
        disable_notification: bool,
    ) -> Result<()> {
        functions::register_user(
            first_name.to_owned(),
            last_name.to_owned(),
            disable_notification,
            self.id(),
        )
        .await
        .map_err(Error::from)
    }

    /// Logs out the account. `TDLib` deletes its local data and closes the client.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn log_out(&self) -> Result<()> {
        functions::log_out(self.id()).await.map_err(Error::from)
    }
}

/// Settings for the phone number login. A desktop client cannot receive calls or read SMS.
fn phone_number_settings() -> PhoneNumberAuthenticationSettings {
    PhoneNumberAuthenticationSettings {
        allow_flash_call: false,
        allow_missed_call: false,
        is_current_phone_number: false,
        has_unknown_phone_number: false,
        allow_sms_retriever_api: false,
        firebase_authentication_settings: None,
        authentication_tokens: Vec::new(),
    }
}
