// SPDX-License-Identifier: GPL-3.0-or-later

//! Texts and input rules of the code page. This module has no widgets.

use gettextrs::{gettext, ngettext};
use telegraph_core::CodeKind;

const SECONDS_PER_MINUTE: u32 = 60;

/// What the user can type for a kind of code.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CodeInput {
    /// Digits. The length is `None` if it is unknown.
    Digits(Option<usize>),
    /// A word or a phrase.
    Text,
    /// This application cannot receive the code.
    Unavailable,
}

impl CodeInput {
    pub fn of(kind: &CodeKind) -> Self {
        match kind {
            CodeKind::TelegramMessage { length }
            | CodeKind::Sms { length }
            | CodeKind::Call { length }
            | CodeKind::MissedCall { length, .. }
            | CodeKind::Fragment { length, .. } => Self::digits(*length),
            CodeKind::FlashCall { .. } => Self::Digits(None),
            CodeKind::SmsWord { .. } | CodeKind::SmsPhrase { .. } => Self::Text,
            CodeKind::FirebaseAndroid { .. } | CodeKind::FirebaseIos { .. } => Self::Unavailable,
        }
    }

    /// `TDLib` gives the length 0 when it does not know the length.
    pub fn digits(length: u32) -> Self {
        Self::Digits(usize::try_from(length).ok().filter(|&length| length > 0))
    }

    /// Removes what the input does not accept, for example the spaces of a pasted code.
    pub fn sanitize(self, text: &str) -> String {
        match self {
            Self::Digits(length) => text
                .chars()
                .filter(char::is_ascii_digit)
                .take(length.unwrap_or(usize::MAX))
                .collect(),
            Self::Text | Self::Unavailable => text.to_owned(),
        }
    }

    /// Tells if the code has all its digits, so that the page can send it.
    pub fn is_complete(self, code: &str) -> bool {
        matches!(self, Self::Digits(Some(length)) if code.len() == length)
    }
}

/// Returns the text that tells the user where to find the code. It is plain text, not markup.
pub fn subtitle_for(kind: &CodeKind, phone: &str) -> String {
    match kind {
        CodeKind::TelegramMessage { .. } => {
            gettext("We sent the code to the Telegram app on your other device.")
        }
        CodeKind::Sms { .. } => {
            gettext("We sent an SMS with the code to {phone}.").replace("{phone}", phone)
        }
        CodeKind::SmsWord { first_letter } if first_letter.0.is_empty() => {
            gettext("Enter the word from the SMS.")
        }
        CodeKind::SmsWord { first_letter } => {
            gettext("Enter the word from the SMS. It starts with “{letter}”.")
                .replace("{letter}", &first_letter.0)
        }
        CodeKind::SmsPhrase { first_word } if first_word.0.is_empty() => {
            gettext("Enter the phrase from the SMS.")
        }
        CodeKind::SmsPhrase { first_word } => {
            gettext("Enter the phrase from the SMS. It starts with “{word}”.")
                .replace("{word}", &first_word.0)
        }
        CodeKind::Call { .. } => {
            gettext("We are calling {phone}. Listen for the code.").replace("{phone}", phone)
        }
        CodeKind::FlashCall { pattern } => flash_call_subtitle(pattern),
        CodeKind::MissedCall { prefix, length } => missed_call_subtitle(prefix, *length),
        CodeKind::Fragment { .. } => gettext("Get the code in Fragment."),
        CodeKind::FirebaseAndroid { .. } | CodeKind::FirebaseIos { .. } => gettext(
            "Telegraph cannot receive this code. Use a Telegram app on another device, or wait and then request an SMS.",
        ),
    }
}

fn flash_call_subtitle(pattern: &str) -> String {
    if pattern.is_empty() {
        return gettext("Enter the last digits of the number that calls you.");
    }
    gettext("Enter the last digits of the number that calls you. The number looks like {pattern}.")
        .replace("{pattern}", pattern)
}

fn missed_call_subtitle(prefix: &str, length: u32) -> String {
    if length == 0 {
        return flash_call_subtitle("");
    }
    ngettext(
        "Enter the last {count} digit of the number that calls you. The number starts with {prefix}.",
        "Enter the last {count} digits of the number that calls you. The number starts with {prefix}.",
        length,
    )
    .replace("{count}", &length.to_string())
    .replace("{prefix}", prefix)
}

/// Returns the label of the button that asks for a code of the given kind.
pub fn resend_label(next_kind: &CodeKind) -> String {
    match next_kind {
        CodeKind::TelegramMessage { .. } => gettext("Send Code via Telegram"),
        CodeKind::Sms { .. } | CodeKind::SmsWord { .. } | CodeKind::SmsPhrase { .. } => {
            gettext("Send Code via SMS")
        }
        CodeKind::Call { .. } | CodeKind::FlashCall { .. } | CodeKind::MissedCall { .. } => {
            gettext("Send Code via Phone Call")
        }
        CodeKind::Fragment { .. } => gettext("Send Code via Fragment"),
        CodeKind::FirebaseAndroid { .. } | CodeKind::FirebaseIos { .. } => gettext("Send New Code"),
    }
}

/// Returns the label of the resend button while the user must wait.
pub fn countdown_label(seconds: u32) -> String {
    // Translators: {time} is a duration in minutes and seconds, for example 0:42.
    gettext("Resend in {time}").replace("{time}", &format_countdown(seconds))
}

/// Formats seconds as `m:ss`.
fn format_countdown(seconds: u32) -> String {
    format!(
        "{}:{:02}",
        seconds / SECONDS_PER_MINUTE,
        seconds % SECONDS_PER_MINUTE
    )
}

#[cfg(test)]
mod tests {
    use telegraph_core::log::Redacted;

    use super::*;

    const PHONE: &str = "+999 66 1";

    fn every_kind() -> Vec<CodeKind> {
        let text = |value: &str| Redacted(value.to_owned());
        vec![
            CodeKind::TelegramMessage { length: 5 },
            CodeKind::Sms { length: 5 },
            CodeKind::SmsWord {
                first_letter: text(""),
            },
            CodeKind::SmsWord {
                first_letter: text("a"),
            },
            CodeKind::SmsPhrase {
                first_word: text(""),
            },
            CodeKind::SmsPhrase {
                first_word: text("blue"),
            },
            CodeKind::Call { length: 5 },
            CodeKind::FlashCall {
                pattern: String::new(),
            },
            CodeKind::FlashCall {
                pattern: "+1***".to_owned(),
            },
            CodeKind::MissedCall {
                prefix: "+1".to_owned(),
                length: 0,
            },
            CodeKind::MissedCall {
                prefix: "+1".to_owned(),
                length: 5,
            },
            CodeKind::Fragment {
                url: text("https://fragment.com"),
                length: 5,
            },
            CodeKind::FirebaseAndroid { length: 5 },
            CodeKind::FirebaseIos { length: 5 },
        ]
    }

    #[test]
    fn subtitle_for_fills_every_placeholder_of_every_kind() {
        for kind in every_kind() {
            let subtitle = subtitle_for(&kind, PHONE);
            assert!(!subtitle.is_empty(), "kind {kind:?}");
            assert!(!subtitle.contains('{'), "subtitle {subtitle:?}");
        }
    }

    #[test]
    fn subtitle_for_shows_the_phone_number_of_an_sms() {
        let subtitle = subtitle_for(&CodeKind::Sms { length: 5 }, PHONE);
        assert!(subtitle.contains(PHONE), "subtitle {subtitle:?}");
    }

    #[test]
    fn resend_label_is_not_empty_for_any_kind() {
        for kind in every_kind() {
            assert!(!resend_label(&kind).is_empty(), "kind {kind:?}");
        }
    }

    #[test]
    fn sanitize_keeps_only_digits_up_to_the_length() {
        assert_eq!(CodeInput::Digits(Some(5)).sanitize("12-345 6"), "12345");
        assert_eq!(CodeInput::Digits(None).sanitize("1a2"), "12");
        assert_eq!(CodeInput::Text.sanitize("blue sky"), "blue sky");
    }

    #[test]
    fn is_complete_needs_a_known_length() {
        assert!(CodeInput::Digits(Some(5)).is_complete("12345"));
        assert!(!CodeInput::Digits(Some(5)).is_complete("1234"));
        assert!(!CodeInput::Digits(None).is_complete("12345"));
        assert!(!CodeInput::Text.is_complete("blue"));
    }

    #[test]
    fn of_reads_an_unknown_length_as_none() {
        let kind = CodeKind::Sms { length: 0 };
        assert_eq!(CodeInput::of(&kind), CodeInput::Digits(None));
    }

    #[test]
    fn format_countdown_pads_the_seconds() {
        for (seconds, text) in [(0, "0:00"), (9, "0:09"), (42, "0:42"), (125, "2:05")] {
            assert_eq!(format_countdown(seconds), text, "{seconds} s");
        }
    }
}
