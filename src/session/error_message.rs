// SPDX-License-Identifier: GPL-3.0-or-later

//! Translated messages for the errors of the core crate.

use gettextrs::{gettext, ngettext};
use telegraph_core::Error;

const SECONDS_PER_MINUTE: u32 = 60;
const SECONDS_PER_HOUR: u32 = 60 * SECONDS_PER_MINUTE;

/// Placeholder for the number in the flood wait messages.
const COUNT_PLACEHOLDER: &str = "{count}";

/// Returns the message that the user sees. It never holds the `TDLib` error text.
///
/// [`Error`] is non-exhaustive. The variants without advice for the user get a general message.
pub fn user_message(error: &Error) -> String {
    match error {
        Error::InvalidPhoneNumber => gettext("The phone number is not valid."),
        Error::PhoneNumberBanned => gettext("Telegram has banned this phone number."),
        Error::InvalidCode => gettext("The code is not correct."),
        Error::CodeExpired => gettext("The code has expired. Request a new code."),
        Error::InvalidPassword => gettext("The password is not correct."),
        Error::InvalidEmail => gettext("The email address is not valid."),
        Error::FloodWait { seconds } => flood_wait_message(*seconds),
        Error::Network => gettext("Network error. Check your connection and try again."),
        _ => gettext("Something went wrong. Try again."),
    }
}

/// Tells how long to wait, in the largest unit that fits. The number is rounded up.
fn flood_wait_message(seconds: u32) -> String {
    let unit_secs = match seconds {
        s if s < SECONDS_PER_MINUTE => 1,
        s if s < SECONDS_PER_HOUR => SECONDS_PER_MINUTE,
        _ => SECONDS_PER_HOUR,
    };
    let count = seconds.max(1).div_ceil(unit_secs);
    // `xgettext` reads only literal strings, so each unit needs its own `ngettext` call.
    let message = match unit_secs {
        SECONDS_PER_HOUR => ngettext(
            "Too many attempts. Try again in {count} hour.",
            "Too many attempts. Try again in {count} hours.",
            count,
        ),
        SECONDS_PER_MINUTE => ngettext(
            "Too many attempts. Try again in {count} minute.",
            "Too many attempts. Try again in {count} minutes.",
            count,
        ),
        _ => ngettext(
            "Too many attempts. Try again in {count} second.",
            "Too many attempts. Try again in {count} seconds.",
            count,
        ),
    };
    message.replace(COUNT_PLACEHOLDER, &count.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_message_is_not_empty_for_any_error() {
        let errors = [
            Error::Tdlib {
                code: 400,
                message: "RAW_TEXT".to_owned(),
            },
            Error::InvalidPhoneNumber,
            Error::PhoneNumberBanned,
            Error::InvalidCode,
            Error::CodeExpired,
            Error::InvalidPassword,
            Error::InvalidEmail,
            Error::FloodWait { seconds: 1 },
            Error::Network,
            Error::Closed,
        ];
        for error in errors {
            let message = user_message(&error);
            assert!(!message.is_empty(), "error {error:?}");
            assert!(!message.contains("RAW_TEXT"), "message {message:?}");
        }
    }

    #[test]
    fn flood_wait_message_uses_the_largest_unit() {
        for (seconds, duration) in [
            (0, "1 second."),
            (1, "1 second."),
            (59, "59 seconds."),
            (60, "1 minute."),
            (61, "2 minutes."),
            (300, "5 minutes."),
            (3600, "1 hour."),
            (3601, "2 hours."),
        ] {
            let message = flood_wait_message(seconds);
            assert!(message.ends_with(duration), "{seconds} s gives {message:?}");
        }
    }
}
