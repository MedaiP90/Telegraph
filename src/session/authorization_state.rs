// SPDX-License-Identifier: GPL-3.0-or-later

//! The authorization state as a `GObject` enum, so that it can be a property.

use gtk::glib;
use telegraph_core::AuthorizationStateKind;

/// Step of the login flow of a `Session`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, glib::Enum)]
#[enum_type(name = "TelegraphAuthorizationState")]
pub enum AuthorizationState {
    #[default]
    WaitParameters,
    WaitPhoneNumber,
    WaitPremiumPurchase,
    WaitEmailAddress,
    WaitEmailCode,
    WaitCode,
    WaitOtherDeviceConfirmation,
    WaitRegistration,
    WaitPassword,
    Ready,
    LoggingOut,
    Closing,
    Closed,
}

impl From<AuthorizationStateKind> for AuthorizationState {
    fn from(kind: AuthorizationStateKind) -> Self {
        match kind {
            AuthorizationStateKind::WaitParameters => Self::WaitParameters,
            AuthorizationStateKind::WaitPhoneNumber => Self::WaitPhoneNumber,
            AuthorizationStateKind::WaitPremiumPurchase => Self::WaitPremiumPurchase,
            AuthorizationStateKind::WaitEmailAddress => Self::WaitEmailAddress,
            AuthorizationStateKind::WaitEmailCode => Self::WaitEmailCode,
            AuthorizationStateKind::WaitCode => Self::WaitCode,
            AuthorizationStateKind::WaitOtherDeviceConfirmation => {
                Self::WaitOtherDeviceConfirmation
            }
            AuthorizationStateKind::WaitRegistration => Self::WaitRegistration,
            AuthorizationStateKind::WaitPassword => Self::WaitPassword,
            AuthorizationStateKind::Ready => Self::Ready,
            AuthorizationStateKind::LoggingOut => Self::LoggingOut,
            AuthorizationStateKind::Closing => Self::Closing,
            AuthorizationStateKind::Closed => Self::Closed,
        }
    }
}
