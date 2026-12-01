// SPDX-License-Identifier: GPL-3.0-or-later

//! The authorization state of an account, without the data that comes with it.

use tdlib_rs::enums::AuthorizationState;

/// Step of the login flow. The application shows one screen for each step.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AuthorizationStateKind {
    /// `TDLib` waits for `setTdlibParameters`.
    WaitParameters,
    /// `TDLib` waits for the phone number.
    WaitPhoneNumber,
    /// `TDLib` waits for a Telegram Premium purchase before it logs in.
    WaitPremiumPurchase,
    /// `TDLib` waits for the e-mail address.
    WaitEmailAddress,
    /// `TDLib` waits for the code sent to the e-mail address.
    WaitEmailCode,
    /// `TDLib` waits for the login code.
    WaitCode,
    /// `TDLib` waits for the user to confirm the login on another device.
    WaitOtherDeviceConfirmation,
    /// `TDLib` waits for the name of a new user.
    WaitRegistration,
    /// `TDLib` waits for the two-step verification password.
    WaitPassword,
    /// The account is logged in.
    Ready,
    /// The account is logging out.
    LoggingOut,
    /// The client is closing.
    Closing,
    /// The client is closed. `TDLib` sends no more updates.
    Closed,
}

/// Maps a `TDLib` authorization state to its step. The state data is dropped.
#[must_use]
pub fn map_authorization_state(state: &AuthorizationState) -> AuthorizationStateKind {
    match state {
        AuthorizationState::WaitTdlibParameters => AuthorizationStateKind::WaitParameters,
        AuthorizationState::WaitPhoneNumber => AuthorizationStateKind::WaitPhoneNumber,
        AuthorizationState::WaitPremiumPurchase(_) => AuthorizationStateKind::WaitPremiumPurchase,
        AuthorizationState::WaitEmailAddress(_) => AuthorizationStateKind::WaitEmailAddress,
        AuthorizationState::WaitEmailCode(_) => AuthorizationStateKind::WaitEmailCode,
        AuthorizationState::WaitCode(_) => AuthorizationStateKind::WaitCode,
        AuthorizationState::WaitOtherDeviceConfirmation(_) => {
            AuthorizationStateKind::WaitOtherDeviceConfirmation
        }
        AuthorizationState::WaitRegistration(_) => AuthorizationStateKind::WaitRegistration,
        AuthorizationState::WaitPassword(_) => AuthorizationStateKind::WaitPassword,
        AuthorizationState::Ready => AuthorizationStateKind::Ready,
        AuthorizationState::LoggingOut => AuthorizationStateKind::LoggingOut,
        AuthorizationState::Closing => AuthorizationStateKind::Closing,
        AuthorizationState::Closed => AuthorizationStateKind::Closed,
    }
}

#[cfg(test)]
mod tests {
    use tdlib_rs::enums::AuthenticationCodeType;
    use tdlib_rs::types;

    use super::*;

    fn wait_code() -> types::AuthorizationStateWaitCode {
        types::AuthorizationStateWaitCode {
            code_info: types::AuthenticationCodeInfo {
                phone_number: String::new(),
                r#type: AuthenticationCodeType::Sms(types::AuthenticationCodeTypeSms { length: 5 }),
                next_type: None,
                timeout: 0,
            },
        }
    }

    #[test]
    fn map_authorization_state_covers_every_variant() {
        let cases = [
            (
                AuthorizationState::WaitTdlibParameters,
                AuthorizationStateKind::WaitParameters,
            ),
            (
                AuthorizationState::WaitPhoneNumber,
                AuthorizationStateKind::WaitPhoneNumber,
            ),
            (
                AuthorizationState::WaitPremiumPurchase(
                    types::AuthorizationStateWaitPremiumPurchase::default(),
                ),
                AuthorizationStateKind::WaitPremiumPurchase,
            ),
            (
                AuthorizationState::WaitEmailAddress(
                    types::AuthorizationStateWaitEmailAddress::default(),
                ),
                AuthorizationStateKind::WaitEmailAddress,
            ),
            (
                AuthorizationState::WaitEmailCode(types::AuthorizationStateWaitEmailCode::default()),
                AuthorizationStateKind::WaitEmailCode,
            ),
            (
                AuthorizationState::WaitCode(wait_code()),
                AuthorizationStateKind::WaitCode,
            ),
            (
                AuthorizationState::WaitOtherDeviceConfirmation(
                    types::AuthorizationStateWaitOtherDeviceConfirmation::default(),
                ),
                AuthorizationStateKind::WaitOtherDeviceConfirmation,
            ),
            (
                AuthorizationState::WaitRegistration(
                    types::AuthorizationStateWaitRegistration::default(),
                ),
                AuthorizationStateKind::WaitRegistration,
            ),
            (
                AuthorizationState::WaitPassword(types::AuthorizationStateWaitPassword::default()),
                AuthorizationStateKind::WaitPassword,
            ),
            (AuthorizationState::Ready, AuthorizationStateKind::Ready),
            (
                AuthorizationState::LoggingOut,
                AuthorizationStateKind::LoggingOut,
            ),
            (AuthorizationState::Closing, AuthorizationStateKind::Closing),
            (AuthorizationState::Closed, AuthorizationStateKind::Closed),
        ];
        for (state, expected) in cases {
            assert_eq!(map_authorization_state(&state), expected, "state {state:?}");
        }
    }
}
