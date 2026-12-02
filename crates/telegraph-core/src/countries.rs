// SPDX-License-Identifier: GPL-3.0-or-later

//! Countries and phone numbers: the requests and the pure text logic.
//!
//! A phone number is personal data. Do not log it.

use tdlib_rs::enums::{self, OptionValue};
use tdlib_rs::functions;
use tdlib_rs::types::{CountryInfo, OptionValueString, PhoneNumberInfo};

use crate::client::Client;
use crate::error::{Error, Result};

/// `TDLib` options that select the language of the texts from Telegram. `TDLib` uses English
/// until both have a value.
const LANGUAGE_PACK_OPTION: &str = "localization_target";
const LANGUAGE_OPTION: &str = "language_pack_id";

/// Set of Telegram translations for desktop applications.
const LANGUAGE_PACK: &str = "tdesktop";

/// Lengths of a full phone number that can be valid, with the calling code (E.164).
const PLAUSIBLE_DIGITS: std::ops::RangeInclusive<usize> = 7..=15;

/// Character that `TDLib` uses for a digit that the user did not type yet.
const MISSING_DIGIT: char = '-';

/// Offset from an ASCII capital letter to its regional indicator symbol.
const REGIONAL_INDICATOR_OFFSET: u32 = 0x1F1E6 - 'A' as u32;

impl Client {
    /// Selects the language of the texts from Telegram, for example the country names.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the language.
    pub async fn set_language(&self, language_code: &str) -> Result<()> {
        self.set_text_option(LANGUAGE_PACK_OPTION, LANGUAGE_PACK)
            .await?;
        self.set_text_option(LANGUAGE_OPTION, language_code).await
    }

    async fn set_text_option(&self, name: &str, value: &str) -> Result<()> {
        let value = OptionValue::String(OptionValueString {
            value: value.to_owned(),
        });
        functions::set_option(name.to_owned(), Some(value), self.id())
            .await
            .map_err(Error::from)
    }

    /// Returns all countries, hidden countries included.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` cannot give the list.
    pub async fn countries(&self) -> Result<Vec<CountryInfo>> {
        let enums::Countries::Countries(list) = functions::get_countries(self.id()).await?;
        Ok(list.countries)
    }

    /// Returns the country and the format of a number that starts with `digits`.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` cannot read the prefix.
    pub async fn phone_number_info(&self, digits: &str) -> Result<PhoneNumberInfo> {
        let enums::PhoneNumberInfo::PhoneNumberInfo(info) =
            functions::get_phone_number_info(digits.to_owned(), self.id()).await?;
        Ok(info)
    }
}

/// Removes all characters but the digits and a `+` at the start.
#[must_use]
pub fn normalize_phone_number(text: &str) -> String {
    let text = text.trim_start();
    let plus = if text.starts_with('+') { "+" } else { "" };
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    format!("{plus}{digits}")
}

/// Tells if a full number, with the calling code, is long enough and not too long.
#[must_use]
pub fn is_plausible_phone_number(number: &str) -> bool {
    let digits = number.chars().filter(char::is_ascii_digit).count();
    PLAUSIBLE_DIGITS.contains(&digits)
}

/// Returns the full number of the input: `text` itself if it starts with `+`,
/// else `+`, the calling code, and the digits of `text`. Empty if the code is unknown.
#[must_use]
pub fn full_phone_number(calling_code: &str, text: &str) -> String {
    let number = normalize_phone_number(text);
    if number.starts_with('+') {
        number
    } else if calling_code.is_empty() {
        String::new()
    } else {
        format!("+{calling_code}{number}")
    }
}

/// Returns the typed part of a formatted number from `TDLib`.
///
/// For example, `333 1-- ----` gives `333 1`.
#[must_use]
pub fn typed_part(formatted: &str) -> &str {
    let end = formatted.find(MISSING_DIGIT).unwrap_or(formatted.len());
    formatted[..end].trim_end()
}

/// Returns the national part that can replace the typed number.
///
/// `digits` is the full number without `+`. `formatted` is the national format from `TDLib`.
/// Returns `None` if the format would lose or add digits.
#[must_use]
pub fn national_part<'info>(
    digits: &str,
    calling_code: &str,
    formatted: &'info str,
) -> Option<&'info str> {
    let national = typed_part(formatted);
    (digits.strip_prefix(calling_code) == Some(&normalize_phone_number(national)))
        .then_some(national)
}

/// Returns a calling code as the user reads it, for example `+39`. Empty stays empty.
#[must_use]
pub fn dial_code(calling_code: &str) -> String {
    if calling_code.is_empty() {
        String::new()
    } else {
        format!("+{calling_code}")
    }
}

/// Returns the cursor position in `new` that follows the same digit as `position` in `old`.
///
/// Positions count characters. A reformat then does not move the cursor of the user.
#[must_use]
pub fn cursor_after_reformat(old: &str, position: usize, new: &str) -> usize {
    let digits_before = old
        .chars()
        .take(position)
        .filter(char::is_ascii_digit)
        .count();
    // The user is at the end: stay there, also when the new text lost a prefix.
    if position >= old.chars().count() {
        return new.chars().count();
    }
    let mut seen = 0;
    for (index, character) in new.chars().enumerate() {
        if seen == digits_before {
            return index;
        }
        seen += usize::from(character.is_ascii_digit());
    }
    new.chars().count()
}

/// Returns the flag emoji of a two-letter country code. Other codes give an empty text.
#[must_use]
pub fn flag_emoji(country_code: &str) -> String {
    if country_code.len() != 2 || !country_code.chars().all(|c| c.is_ascii_uppercase()) {
        return String::new();
    }
    country_code
        .chars()
        .filter_map(|c| char::from_u32(u32::from(c) + REGIONAL_INDICATOR_OFFSET))
        .collect()
}

/// Returns the country code of a locale name, for example `IT` for `it_IT.UTF-8`.
#[must_use]
pub fn locale_region(locale: &str) -> Option<&str> {
    let (_, rest) = locale.split_once('_')?;
    let region = rest.split(['.', '@']).next()?;
    (region.len() == 2).then_some(region)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_keeps_plus_and_digits() {
        for (text, expected) in [
            ("+39 333-123 (45)", "+3933312345"),
            (" 333 123", "333123"),
            ("3+3", "33"),
            ("abc", ""),
            ("+", "+"),
        ] {
            assert_eq!(normalize_phone_number(text), expected, "text {text:?}");
        }
    }

    #[test]
    fn plausible_number_has_7_to_15_digits() {
        assert!(!is_plausible_phone_number("+39333"));
        assert!(is_plausible_phone_number("+9996621234"));
        assert!(is_plausible_phone_number("+123456789012345"));
        assert!(!is_plausible_phone_number("+1234567890123456"));
    }

    #[test]
    fn full_number_adds_the_calling_code() {
        assert_eq!(full_phone_number("39", "333 12"), "+3933312");
        assert_eq!(full_phone_number("39", "+999 66 2"), "+999662");
        assert_eq!(full_phone_number("", "333"), "");
    }

    #[test]
    fn typed_part_cuts_the_missing_digits() {
        for (formatted, expected) in [
            ("--- --- ----", ""),
            ("3-- --- ----", "3"),
            ("333 --- ----", "333"),
            ("333 1-- ----", "333 1"),
            ("333 123 4567", "333 123 4567"),
            ("", ""),
        ] {
            assert_eq!(typed_part(formatted), expected, "format {formatted:?}");
        }
    }

    #[test]
    fn national_part_never_changes_the_digits() {
        assert_eq!(national_part("39333", "39", "333 --- ----"), Some("333"));
        assert_eq!(national_part("39", "39", "--- --- ----"), Some(""));
        assert_eq!(national_part("39333", "39", "33- --- ----"), None);
        assert_eq!(national_part("39333", "49", "333"), None);
    }

    #[test]
    fn dial_code_adds_plus() {
        assert_eq!(dial_code("39"), "+39");
        assert_eq!(dial_code(""), "");
    }

    #[test]
    fn cursor_stays_after_the_same_digit() {
        // At the end.
        assert_eq!(cursor_after_reformat("3331", 4, "333 1"), 5);
        assert_eq!(cursor_after_reformat("+39333", 6, "333"), 3);
        // In the middle, after the second digit.
        assert_eq!(cursor_after_reformat("3331", 2, "333 1"), 2);
        // After the fourth digit, the new space is before it.
        assert_eq!(cursor_after_reformat("33315", 4, "333 15"), 5);
    }

    #[test]
    fn flag_emoji_needs_two_capital_letters() {
        assert_eq!(flag_emoji("IT"), "🇮🇹");
        assert_eq!(flag_emoji("it"), "");
        assert_eq!(flag_emoji("ITA"), "");
    }

    #[test]
    fn locale_region_reads_the_territory() {
        assert_eq!(locale_region("it_IT.UTF-8"), Some("IT"));
        assert_eq!(locale_region("de_AT@euro"), Some("AT"));
        for locale in ["it", "C", "C.UTF-8", ""] {
            assert_eq!(locale_region(locale), None, "locale {locale:?}");
        }
    }
}
