// SPDX-License-Identifier: GPL-3.0-or-later

//! Selects the login page of each authorization state.

use gettextrs::gettext;

use crate::session::AuthorizationState;

/// Page of the login flow.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoginPage {
    Loading,
    Phone,
    Code,
    EmailAddress,
    EmailCode,
    Password,
    Registration,
    OtherDevice,
    Premium,
}

impl LoginPage {
    /// Returns the tag that identifies the page in the navigation view.
    pub fn tag(self) -> &'static str {
        match self {
            Self::Loading => "loading",
            Self::Phone => "phone",
            Self::Code => "code",
            Self::EmailAddress => "email-address",
            Self::EmailCode => "email-code",
            Self::Password => "password",
            Self::Registration => "registration",
            Self::OtherDevice => "other-device",
            Self::Premium => "premium",
        }
    }

    /// Returns the translated title of the page.
    pub fn title(self) -> String {
        match self {
            Self::Loading => gettext("Loading"),
            Self::Phone => gettext("Phone Number"),
            Self::Code => gettext("Enter Code"),
            Self::EmailAddress => gettext("Your Email"),
            Self::EmailCode => gettext("Check Your Email"),
            Self::Password => gettext("Password"),
            Self::Registration => gettext("Registration"),
            Self::OtherDevice => gettext("Confirm on Another Device"),
            Self::Premium => gettext("Telegram Premium Required"),
        }
    }
}

/// Returns the page that shows the state.
///
/// The window hides the login flow in `Ready`. The loading page then drops the typed secrets.
pub fn page_for_state(state: AuthorizationState) -> LoginPage {
    match state {
        AuthorizationState::WaitParameters
        | AuthorizationState::Ready
        | AuthorizationState::LoggingOut
        | AuthorizationState::Closing
        | AuthorizationState::Closed => LoginPage::Loading,
        AuthorizationState::WaitPhoneNumber => LoginPage::Phone,
        AuthorizationState::WaitCode => LoginPage::Code,
        AuthorizationState::WaitEmailAddress => LoginPage::EmailAddress,
        AuthorizationState::WaitEmailCode => LoginPage::EmailCode,
        AuthorizationState::WaitPassword => LoginPage::Password,
        AuthorizationState::WaitRegistration => LoginPage::Registration,
        AuthorizationState::WaitOtherDeviceConfirmation => LoginPage::OtherDevice,
        AuthorizationState::WaitPremiumPurchase => LoginPage::Premium,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_for_state_maps_every_state() {
        use AuthorizationState as State;
        for (state, page) in [
            (State::WaitParameters, LoginPage::Loading),
            (State::WaitPhoneNumber, LoginPage::Phone),
            (State::WaitPremiumPurchase, LoginPage::Premium),
            (State::WaitEmailAddress, LoginPage::EmailAddress),
            (State::WaitEmailCode, LoginPage::EmailCode),
            (State::WaitCode, LoginPage::Code),
            (State::WaitOtherDeviceConfirmation, LoginPage::OtherDevice),
            (State::WaitRegistration, LoginPage::Registration),
            (State::WaitPassword, LoginPage::Password),
            (State::Ready, LoginPage::Loading),
            (State::LoggingOut, LoginPage::Loading),
            (State::Closing, LoginPage::Loading),
            (State::Closed, LoginPage::Loading),
        ] {
            assert_eq!(page_for_state(state), page, "state {state:?}");
        }
    }
}
