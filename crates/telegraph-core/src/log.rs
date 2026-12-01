// SPDX-License-Identifier: GPL-3.0-or-later

//! Logging helpers: `TDLib` verbosity and a wrapper that hides secrets.

use std::env;
use std::fmt::{self, Debug, Display, Formatter};

/// Environment variable that sets the `TDLib` log verbosity.
pub const TDLIB_VERBOSITY_ENV: &str = "TELEGRAPH_TDLIB_VERBOSITY";

/// Verbosity used when the variable is unset or invalid.
pub const DEFAULT_TDLIB_VERBOSITY: u8 = 1;

/// Highest verbosity level that `TDLib` accepts for this setting.
const MAX_TDLIB_VERBOSITY: u8 = 5;

/// Wrapper for secret values (phone numbers, codes, passwords, tokens).
///
/// Its `Debug` and `Display` output is always `[redacted]`, so the value
/// cannot reach a log through formatting.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub struct Redacted<T>(pub T);

impl<T> Debug for Redacted<T> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("[redacted]")
    }
}

impl<T> Display for Redacted<T> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("[redacted]")
    }
}

/// Reads the `TDLib` verbosity (0 to 5) from `TELEGRAPH_TDLIB_VERBOSITY`.
///
/// An unset variable gives the default. An invalid or out-of-range value
/// gives the default and logs a warning.
#[must_use]
pub fn tdlib_verbosity() -> u8 {
    parse_verbosity(env::var(TDLIB_VERBOSITY_ENV).ok().as_deref())
}

fn parse_verbosity(value: Option<&str>) -> u8 {
    let Some(value) = value else {
        return DEFAULT_TDLIB_VERBOSITY;
    };
    match value.trim().parse::<u8>() {
        Ok(level) if level <= MAX_TDLIB_VERBOSITY => level,
        _ => {
            tracing::warn!(
                "invalid {TDLIB_VERBOSITY_ENV} value {value:?}: \
                 use 0 to {MAX_TDLIB_VERBOSITY}, falling back to {DEFAULT_TDLIB_VERBOSITY}"
            );
            DEFAULT_TDLIB_VERBOSITY
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacted_debug_hides_value() {
        assert_eq!(format!("{:?}", Redacted("123")), "[redacted]");
    }

    #[test]
    fn redacted_display_hides_value() {
        assert_eq!(Redacted("123").to_string(), "[redacted]");
    }

    #[test]
    fn verbosity_defaults_when_unset() {
        assert_eq!(parse_verbosity(None), DEFAULT_TDLIB_VERBOSITY);
    }

    #[test]
    fn verbosity_accepts_valid_levels() {
        assert_eq!(parse_verbosity(Some("0")), 0);
        assert_eq!(parse_verbosity(Some(" 5 ")), 5);
    }

    #[test]
    fn verbosity_defaults_for_invalid_text() {
        assert_eq!(parse_verbosity(Some("loud")), DEFAULT_TDLIB_VERBOSITY);
        assert_eq!(parse_verbosity(Some("")), DEFAULT_TDLIB_VERBOSITY);
    }

    #[test]
    fn verbosity_defaults_when_out_of_range() {
        assert_eq!(parse_verbosity(Some("6")), DEFAULT_TDLIB_VERBOSITY);
        assert_eq!(parse_verbosity(Some("-1")), DEFAULT_TDLIB_VERBOSITY);
    }
}
