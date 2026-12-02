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
/// An unset variable gives the default. A value that is not a number gives
/// the default and logs a warning. A number out of range is clamped to
/// 0 to 5 and logs a warning.
#[must_use]
pub fn tdlib_verbosity() -> u8 {
    parse_verbosity(env::var(TDLIB_VERBOSITY_ENV).ok().as_deref())
}

fn parse_verbosity(value: Option<&str>) -> u8 {
    let Some(value) = value else {
        return DEFAULT_TDLIB_VERBOSITY;
    };
    let Ok(level) = value.trim().parse::<i64>() else {
        tracing::warn!(
            "invalid {TDLIB_VERBOSITY_ENV} value {value:?}: \
             use 0 to {MAX_TDLIB_VERBOSITY}, falling back to {DEFAULT_TDLIB_VERBOSITY}"
        );
        return DEFAULT_TDLIB_VERBOSITY;
    };
    let clamped = level.clamp(0, i64::from(MAX_TDLIB_VERBOSITY));
    if clamped != level {
        tracing::warn!("{TDLIB_VERBOSITY_ENV} value {level} is out of range: using {clamped}");
    }
    u8::try_from(clamped).expect("internal error: clamped value fits in u8")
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
    fn verbosity_clamps_when_out_of_range() {
        assert_eq!(parse_verbosity(Some("6")), MAX_TDLIB_VERBOSITY);
        assert_eq!(parse_verbosity(Some("-1")), 0);
    }
}
