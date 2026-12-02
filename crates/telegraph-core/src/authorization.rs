// SPDX-License-Identifier: GPL-3.0-or-later

//! The authorization state of an account: its step and the data of the step.

use tdlib_rs::enums::{self, AuthenticationCodeType, EmailAddressResetState};
use tdlib_rs::types;

use crate::log::Redacted;

/// State of the login flow with the data that its screen needs.
///
/// Personal data is in [`Redacted`] fields, so `Debug` output is safe for logs.
#[derive(Clone, Debug, PartialEq)]
pub enum AuthorizationState {
    /// See [`AuthorizationStateKind::WaitParameters`].
    WaitParameters,
    /// See [`AuthorizationStateKind::WaitPhoneNumber`].
    WaitPhoneNumber,
    /// See [`AuthorizationStateKind::WaitPremiumPurchase`].
    WaitPremiumPurchase,
    /// See [`AuthorizationStateKind::WaitEmailAddress`].
    WaitEmailAddress {
        /// The user can use an Apple ID instead.
        allow_apple: bool,
        /// The user can use a Google ID instead.
        allow_google: bool,
    },
    /// See [`AuthorizationStateKind::WaitEmailCode`].
    WaitEmailCode {
        /// Masked email address that got the code.
        pattern: Redacted<String>,
        /// Length of the code. 0 if unknown.
        code_length: u32,
        /// Tells if the user can reset the email address.
        reset: Option<EmailReset>,
    },
    /// See [`AuthorizationStateKind::WaitCode`].
    WaitCode {
        /// How Telegram sent the code.
        info: CodeInfo,
    },
    /// See [`AuthorizationStateKind::WaitOtherDeviceConfirmation`].
    WaitOtherDeviceConfirmation {
        /// `tg://` link to show as a QR code. It gives access to the account.
        link: Redacted<String>,
    },
    /// See [`AuthorizationStateKind::WaitRegistration`].
    WaitRegistration {
        /// Terms of service that the new user must accept, if there are any.
        terms: Option<TermsOfService>,
    },
    /// See [`AuthorizationStateKind::WaitPassword`].
    WaitPassword {
        /// Password hint. Empty if the user set none.
        hint: Redacted<String>,
        /// The account can recover the password by email.
        has_recovery_email: bool,
        /// Masked recovery email address. Empty until `TDLib` knows it.
        recovery_email_pattern: Redacted<String>,
    },
    /// See [`AuthorizationStateKind::Ready`].
    Ready,
    /// See [`AuthorizationStateKind::LoggingOut`].
    LoggingOut,
    /// See [`AuthorizationStateKind::Closing`].
    Closing,
    /// See [`AuthorizationStateKind::Closed`].
    Closed,
}

/// How Telegram sent the login code and what it can do next.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CodeInfo {
    /// Delivery of the current code.
    pub kind: CodeKind,
    /// Delivery that a resend uses, if a resend is possible.
    pub next_kind: Option<CodeKind>,
    /// Seconds to wait before a resend.
    pub timeout_secs: u32,
    /// Phone number that gets the code.
    pub phone_number: Redacted<String>,
}

/// Delivery of a login code. A length of 0 means that the length is unknown.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CodeKind {
    /// Message in a Telegram app on another device.
    TelegramMessage {
        /// Length of the code.
        length: u32,
    },
    /// SMS with a numeric code.
    Sms {
        /// Length of the code.
        length: u32,
    },
    /// SMS with a word.
    SmsWord {
        /// First letter of the word. Empty if unknown.
        first_letter: Redacted<String>,
    },
    /// SMS with a phrase.
    SmsPhrase {
        /// First word of the phrase. Empty if unknown.
        first_word: Redacted<String>,
    },
    /// Phone call that says the code.
    Call {
        /// Length of the code.
        length: u32,
    },
    /// Cancelled call. The caller number is the code.
    FlashCall {
        /// Pattern of the caller number.
        pattern: String,
    },
    /// Missed call. The last digits of the caller number are the code.
    MissedCall {
        /// Start of the caller number.
        prefix: String,
        /// Number of digits to enter.
        length: u32,
    },
    /// Code on the Fragment website.
    Fragment {
        /// Page that shows the code.
        url: Redacted<String>,
        /// Length of the code.
        length: u32,
    },
    /// Android Firebase delivery. This application cannot receive it.
    FirebaseAndroid {
        /// Length of the code.
        length: u32,
    },
    /// iOS Firebase delivery. This application cannot receive it.
    FirebaseIos {
        /// Length of the code.
        length: u32,
    },
}

/// Possibility to reset the email address of the login.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EmailReset {
    /// The user can ask for a reset.
    Available {
        /// Seconds that the reset takes after the request.
        wait_period_secs: u32,
    },
    /// A reset is in progress.
    Pending {
        /// Seconds until the reset is complete.
        reset_in_secs: u32,
    },
}

/// Terms of service for a new user.
#[derive(Clone, Debug, PartialEq)]
pub struct TermsOfService {
    /// Text with its formatting.
    pub text: types::FormattedText,
    /// Minimum age of the user. 0 if there is none.
    pub min_user_age: u32,
    /// The application must show the terms before the registration.
    pub show_popup: bool,
}

impl AuthorizationState {
    /// Returns the step of the state, without its data.
    #[must_use]
    pub fn kind(&self) -> AuthorizationStateKind {
        match self {
            Self::WaitParameters => AuthorizationStateKind::WaitParameters,
            Self::WaitPhoneNumber => AuthorizationStateKind::WaitPhoneNumber,
            Self::WaitPremiumPurchase => AuthorizationStateKind::WaitPremiumPurchase,
            Self::WaitEmailAddress { .. } => AuthorizationStateKind::WaitEmailAddress,
            Self::WaitEmailCode { .. } => AuthorizationStateKind::WaitEmailCode,
            Self::WaitCode { .. } => AuthorizationStateKind::WaitCode,
            Self::WaitOtherDeviceConfirmation { .. } => {
                AuthorizationStateKind::WaitOtherDeviceConfirmation
            }
            Self::WaitRegistration { .. } => AuthorizationStateKind::WaitRegistration,
            Self::WaitPassword { .. } => AuthorizationStateKind::WaitPassword,
            Self::Ready => AuthorizationStateKind::Ready,
            Self::LoggingOut => AuthorizationStateKind::LoggingOut,
            Self::Closing => AuthorizationStateKind::Closing,
            Self::Closed => AuthorizationStateKind::Closed,
        }
    }
}

impl From<enums::AuthorizationState> for AuthorizationState {
    fn from(state: enums::AuthorizationState) -> Self {
        use enums::AuthorizationState as Tdlib;
        match state {
            Tdlib::WaitTdlibParameters => Self::WaitParameters,
            Tdlib::WaitPhoneNumber => Self::WaitPhoneNumber,
            Tdlib::WaitPremiumPurchase(_) => Self::WaitPremiumPurchase,
            Tdlib::WaitEmailAddress(data) => Self::WaitEmailAddress {
                allow_apple: data.allow_apple_id,
                allow_google: data.allow_google_id,
            },
            Tdlib::WaitEmailCode(data) => Self::WaitEmailCode {
                pattern: Redacted(data.code_info.email_address_pattern),
                code_length: unsigned(data.code_info.length),
                reset: data.email_address_reset_state.map(EmailReset::from),
            },
            Tdlib::WaitCode(data) => Self::WaitCode {
                info: data.code_info.into(),
            },
            Tdlib::WaitOtherDeviceConfirmation(data) => Self::WaitOtherDeviceConfirmation {
                link: Redacted(data.link),
            },
            Tdlib::WaitRegistration(data) => Self::WaitRegistration {
                terms: terms_of_service(data.terms_of_service),
            },
            Tdlib::WaitPassword(data) => Self::WaitPassword {
                hint: Redacted(data.password_hint),
                has_recovery_email: data.has_recovery_email_address,
                recovery_email_pattern: Redacted(data.recovery_email_address_pattern),
            },
            Tdlib::Ready => Self::Ready,
            Tdlib::LoggingOut => Self::LoggingOut,
            Tdlib::Closing => Self::Closing,
            Tdlib::Closed => Self::Closed,
        }
    }
}

impl From<types::AuthenticationCodeInfo> for CodeInfo {
    fn from(info: types::AuthenticationCodeInfo) -> Self {
        Self {
            kind: info.r#type.into(),
            next_kind: info.next_type.map(CodeKind::from),
            timeout_secs: unsigned(info.timeout),
            phone_number: Redacted(info.phone_number),
        }
    }
}

impl From<AuthenticationCodeType> for CodeKind {
    fn from(code_type: AuthenticationCodeType) -> Self {
        use AuthenticationCodeType as Tdlib;
        match code_type {
            Tdlib::TelegramMessage(data) => Self::TelegramMessage {
                length: unsigned(data.length),
            },
            Tdlib::Sms(data) => Self::Sms {
                length: unsigned(data.length),
            },
            Tdlib::SmsWord(data) => Self::SmsWord {
                first_letter: Redacted(data.first_letter),
            },
            Tdlib::SmsPhrase(data) => Self::SmsPhrase {
                first_word: Redacted(data.first_word),
            },
            Tdlib::Call(data) => Self::Call {
                length: unsigned(data.length),
            },
            Tdlib::FlashCall(data) => Self::FlashCall {
                pattern: data.pattern,
            },
            Tdlib::MissedCall(data) => Self::MissedCall {
                prefix: data.phone_number_prefix,
                length: unsigned(data.length),
            },
            Tdlib::Fragment(data) => Self::Fragment {
                url: Redacted(data.url),
                length: unsigned(data.length),
            },
            Tdlib::FirebaseAndroid(data) => Self::FirebaseAndroid {
                length: unsigned(data.length),
            },
            Tdlib::FirebaseIos(data) => Self::FirebaseIos {
                length: unsigned(data.length),
            },
        }
    }
}

impl From<EmailAddressResetState> for EmailReset {
    fn from(state: EmailAddressResetState) -> Self {
        match state {
            EmailAddressResetState::Available(data) => Self::Available {
                wait_period_secs: unsigned(data.wait_period),
            },
            EmailAddressResetState::Pending(data) => Self::Pending {
                reset_in_secs: unsigned(data.reset_in),
            },
        }
    }
}

/// `TDLib` sends an empty text when there are no terms to accept.
fn terms_of_service(terms: types::TermsOfService) -> Option<TermsOfService> {
    (!terms.text.text.is_empty()).then(|| TermsOfService {
        min_user_age: unsigned(terms.min_user_age),
        show_popup: terms.show_popup,
        text: terms.text,
    })
}

/// `TDLib` counts and durations are not negative. A negative value reads as 0.
fn unsigned(value: i32) -> u32 {
    u32::try_from(value).unwrap_or(0)
}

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

#[cfg(test)]
mod tests {
    use tdlib_rs::enums::AuthorizationState as Tdlib;

    use super::*;

    fn code_info(r#type: AuthenticationCodeType) -> types::AuthenticationCodeInfo {
        types::AuthenticationCodeInfo {
            phone_number: "+999".to_owned(),
            r#type,
            next_type: None,
            timeout: 60,
        }
    }

    fn wait_code() -> types::AuthorizationStateWaitCode {
        types::AuthorizationStateWaitCode {
            code_info: code_info(AuthenticationCodeType::Sms(
                types::AuthenticationCodeTypeSms { length: 5 },
            )),
        }
    }

    #[test]
    fn from_tdlib_covers_every_state() {
        let cases = [
            (
                Tdlib::WaitTdlibParameters,
                AuthorizationStateKind::WaitParameters,
            ),
            (
                Tdlib::WaitPhoneNumber,
                AuthorizationStateKind::WaitPhoneNumber,
            ),
            (
                Tdlib::WaitPremiumPurchase(types::AuthorizationStateWaitPremiumPurchase::default()),
                AuthorizationStateKind::WaitPremiumPurchase,
            ),
            (
                Tdlib::WaitEmailAddress(types::AuthorizationStateWaitEmailAddress::default()),
                AuthorizationStateKind::WaitEmailAddress,
            ),
            (
                Tdlib::WaitEmailCode(types::AuthorizationStateWaitEmailCode::default()),
                AuthorizationStateKind::WaitEmailCode,
            ),
            (
                Tdlib::WaitCode(wait_code()),
                AuthorizationStateKind::WaitCode,
            ),
            (
                Tdlib::WaitOtherDeviceConfirmation(
                    types::AuthorizationStateWaitOtherDeviceConfirmation::default(),
                ),
                AuthorizationStateKind::WaitOtherDeviceConfirmation,
            ),
            (
                Tdlib::WaitRegistration(types::AuthorizationStateWaitRegistration::default()),
                AuthorizationStateKind::WaitRegistration,
            ),
            (
                Tdlib::WaitPassword(types::AuthorizationStateWaitPassword::default()),
                AuthorizationStateKind::WaitPassword,
            ),
            (Tdlib::Ready, AuthorizationStateKind::Ready),
            (Tdlib::LoggingOut, AuthorizationStateKind::LoggingOut),
            (Tdlib::Closing, AuthorizationStateKind::Closing),
            (Tdlib::Closed, AuthorizationStateKind::Closed),
        ];
        for (state, expected) in cases {
            let name = format!("{expected:?}");
            assert_eq!(
                AuthorizationState::from(state).kind(),
                expected,
                "state {name}"
            );
        }
    }

    #[test]
    fn from_tdlib_maps_every_code_type() {
        use AuthenticationCodeType as Type;

        let text = || "x".to_owned();
        let secret = || Redacted("x".to_owned());
        let cases = [
            (
                Type::TelegramMessage(types::AuthenticationCodeTypeTelegramMessage { length: 5 }),
                CodeKind::TelegramMessage { length: 5 },
            ),
            (
                Type::Sms(types::AuthenticationCodeTypeSms { length: 5 }),
                CodeKind::Sms { length: 5 },
            ),
            (
                Type::SmsWord(types::AuthenticationCodeTypeSmsWord {
                    first_letter: text(),
                }),
                CodeKind::SmsWord {
                    first_letter: secret(),
                },
            ),
            (
                Type::SmsPhrase(types::AuthenticationCodeTypeSmsPhrase { first_word: text() }),
                CodeKind::SmsPhrase {
                    first_word: secret(),
                },
            ),
            (
                Type::Call(types::AuthenticationCodeTypeCall { length: 5 }),
                CodeKind::Call { length: 5 },
            ),
            (
                Type::FlashCall(types::AuthenticationCodeTypeFlashCall { pattern: text() }),
                CodeKind::FlashCall { pattern: text() },
            ),
            (
                Type::MissedCall(types::AuthenticationCodeTypeMissedCall {
                    phone_number_prefix: text(),
                    length: 5,
                }),
                CodeKind::MissedCall {
                    prefix: text(),
                    length: 5,
                },
            ),
            (
                Type::Fragment(types::AuthenticationCodeTypeFragment {
                    url: text(),
                    length: 5,
                }),
                CodeKind::Fragment {
                    url: secret(),
                    length: 5,
                },
            ),
            (
                Type::FirebaseAndroid(types::AuthenticationCodeTypeFirebaseAndroid {
                    device_verification_parameters:
                        enums::FirebaseDeviceVerificationParameters::SafetyNet(
                            types::FirebaseDeviceVerificationParametersSafetyNet::default(),
                        ),
                    length: 5,
                }),
                CodeKind::FirebaseAndroid { length: 5 },
            ),
            (
                Type::FirebaseIos(types::AuthenticationCodeTypeFirebaseIos {
                    receipt: text(),
                    push_timeout: 1,
                    length: 5,
                }),
                CodeKind::FirebaseIos { length: 5 },
            ),
        ];
        for (code_type, expected) in cases {
            assert_eq!(CodeKind::from(code_type), expected);
        }
    }

    #[test]
    fn from_tdlib_keeps_code_info() {
        let info = CodeInfo::from(code_info(AuthenticationCodeType::Call(
            types::AuthenticationCodeTypeCall { length: -1 },
        )));
        assert_eq!(info.kind, CodeKind::Call { length: 0 });
        assert_eq!(info.next_kind, None);
        assert_eq!(info.timeout_secs, 60);
        assert_eq!(info.phone_number.0, "+999");
    }

    #[test]
    fn from_tdlib_drops_empty_terms_of_service() {
        assert_eq!(terms_of_service(types::TermsOfService::default()), None);
        let mut terms = types::TermsOfService::default();
        terms.text.text = "Terms".to_owned();
        assert!(terms_of_service(terms).is_some());
    }

    #[test]
    fn debug_output_hides_personal_data() {
        let state = AuthorizationState::from(Tdlib::WaitCode(wait_code()));
        assert!(!format!("{state:?}").contains("+999"));
    }
}
