// SPDX-License-Identifier: GPL-3.0-or-later

//! Validation of the Telegram API credentials.
//!
//! `build.rs` includes this file with `#[path]`, so it must not use other
//! modules of the crate. No message here contains a credential value.

/// Length of an API hash in hexadecimal characters.
const API_HASH_LENGTH: usize = 32;

/// Credentials that passed validation.
#[derive(Debug, Eq, PartialEq)]
pub struct Credentials {
    /// Telegram application ID.
    pub api_id: i32,
    /// Telegram application hash.
    pub api_hash: String,
}

/// Reason why the credentials are not usable.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CredentialsError {
    /// `TELEGRAPH_API_ID` is not set.
    MissingApiId,
    /// `TELEGRAPH_API_ID` is not a positive 32-bit integer.
    InvalidApiId,
    /// `TELEGRAPH_API_HASH` is not set.
    MissingApiHash,
    /// `TELEGRAPH_API_HASH` is not 32 hexadecimal characters.
    InvalidApiHash,
}

impl CredentialsError {
    /// Describes the problem without the value that caused it.
    #[must_use]
    pub fn describe(self) -> &'static str {
        match self {
            Self::MissingApiId => "TELEGRAPH_API_ID is not set",
            Self::InvalidApiId => {
                "TELEGRAPH_API_ID must be a positive integer that fits in 32 bits"
            }
            Self::MissingApiHash => "TELEGRAPH_API_HASH is not set",
            Self::InvalidApiHash => "TELEGRAPH_API_HASH must be 32 hexadecimal characters",
        }
    }
}

/// Checks the raw values of `TELEGRAPH_API_ID` and `TELEGRAPH_API_HASH`.
///
/// # Errors
///
/// Returns the first problem found, API ID before API hash.
pub fn validate(
    api_id: Option<&str>,
    api_hash: Option<&str>,
) -> Result<Credentials, CredentialsError> {
    let api_id = api_id.ok_or(CredentialsError::MissingApiId)?;
    let api_id = match api_id.trim().parse::<i32>() {
        Ok(value) if value > 0 => value,
        _ => return Err(CredentialsError::InvalidApiId),
    };
    let api_hash = api_hash.ok_or(CredentialsError::MissingApiHash)?.trim();
    if api_hash.len() != API_HASH_LENGTH || !api_hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(CredentialsError::InvalidApiHash);
    }
    Ok(Credentials {
        api_id,
        api_hash: api_hash.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "0123456789abcdef0123456789ABCDEF";

    #[test]
    fn validate_accepts_valid_values() {
        let credentials = validate(Some("12345"), Some(HASH)).unwrap();
        assert_eq!(credentials.api_id, 12345);
        assert_eq!(credentials.api_hash, HASH);
    }

    #[test]
    fn validate_reports_missing_values() {
        assert_eq!(
            validate(None, Some(HASH)),
            Err(CredentialsError::MissingApiId)
        );
        assert_eq!(
            validate(Some("1"), None),
            Err(CredentialsError::MissingApiHash)
        );
    }

    #[test]
    fn validate_rejects_bad_api_id() {
        for value in ["", "abc", "0", "-5", "2147483648"] {
            assert_eq!(
                validate(Some(value), Some(HASH)),
                Err(CredentialsError::InvalidApiId),
                "value {value:?}"
            );
        }
    }

    #[test]
    fn validate_rejects_bad_api_hash() {
        for value in [
            "",
            "abc",
            "0123456789abcdef0123456789abcdeg",
            "0123456789abcdef0123456789abcdef0",
        ] {
            assert_eq!(
                validate(Some("1"), Some(value)),
                Err(CredentialsError::InvalidApiHash),
                "value {value:?}"
            );
        }
    }

    #[test]
    fn describe_never_contains_values() {
        let text = CredentialsError::InvalidApiHash.describe();
        assert!(!text.contains(HASH));
    }
}
