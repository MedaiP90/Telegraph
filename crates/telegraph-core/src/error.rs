// SPDX-License-Identifier: GPL-3.0-or-later

//! Error type of the crate and the mapping from `TDLib` errors.

use tdlib_rs::types::Error as TdlibError;

/// Prefix of a flood wait error message, followed by the seconds.
const FLOOD_WAIT_PREFIX: &str = "FLOOD_WAIT_";

/// Text before the seconds in a "Too Many Requests" error message.
const RETRY_AFTER_MARKER: &str = "retry after ";

/// `TDLib` error code for a request that the server or the client aborted.
const CODE_INTERNAL: i32 = 500;

/// Error type for all fallible operations of this crate.
#[derive(Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// `TDLib` rejected a request. The message is for logs, not for users.
    #[error("TDLib error {code}: {message}")]
    Tdlib {
        /// `TDLib` error code.
        code: i32,
        /// `TDLib` error message.
        message: String,
    },
    /// Telegram asks the client to wait before it sends more requests.
    #[error("too many requests: retry after {seconds} s")]
    FloodWait {
        /// Seconds to wait.
        seconds: u32,
    },
    /// The request failed because of a network problem.
    #[error("network error")]
    Network,
    /// The client is closed or closing.
    #[error("client is closed")]
    Closed,
}

/// Result type of this crate. The error defaults to [`Error`].
pub type Result<T, E = Error> = std::result::Result<T, E>;

impl From<TdlibError> for Error {
    fn from(error: TdlibError) -> Self {
        if let Some(seconds) = parse_flood_wait(&error.message) {
            return Self::FloodWait { seconds };
        }
        if error.code == CODE_INTERNAL {
            let message = error.message.to_ascii_lowercase();
            if message == "request aborted" {
                return Self::Closed;
            }
            if message.contains("timeout") || message.contains("connection") {
                return Self::Network;
            }
        }
        Self::Tdlib {
            code: error.code,
            message: error.message,
        }
    }
}

/// Reads the wait time from `FLOOD_WAIT_X` or `Too Many Requests: retry after X`.
fn parse_flood_wait(message: &str) -> Option<u32> {
    let rest = if let Some(rest) = message.strip_prefix(FLOOD_WAIT_PREFIX) {
        rest
    } else {
        let start = message.find(RETRY_AFTER_MARKER)? + RETRY_AFTER_MARKER.len();
        &message[start..]
    };
    let digits_end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest[..digits_end].parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tdlib_error(code: i32, message: &str) -> TdlibError {
        TdlibError {
            code,
            message: message.to_owned(),
        }
    }

    #[test]
    fn parse_flood_wait_reads_flood_wait_message() {
        assert_eq!(parse_flood_wait("FLOOD_WAIT_30"), Some(30));
    }

    #[test]
    fn parse_flood_wait_reads_retry_after_message() {
        assert_eq!(
            parse_flood_wait("Too Many Requests: retry after 17"),
            Some(17)
        );
    }

    #[test]
    fn parse_flood_wait_rejects_other_messages() {
        for message in [
            "",
            "FLOOD_WAIT_",
            "FLOOD_WAIT_x",
            "retry after ",
            "PHONE_CODE_INVALID",
        ] {
            assert_eq!(parse_flood_wait(message), None, "message {message:?}");
        }
    }

    #[test]
    fn parse_flood_wait_rejects_overflow() {
        assert_eq!(parse_flood_wait("FLOOD_WAIT_99999999999"), None);
    }

    #[test]
    fn from_maps_flood_wait() {
        let error = Error::from(tdlib_error(429, "Too Many Requests: retry after 5"));
        assert_eq!(error, Error::FloodWait { seconds: 5 });
    }

    #[test]
    fn from_maps_aborted_request_to_closed() {
        assert_eq!(
            Error::from(tdlib_error(500, "Request aborted")),
            Error::Closed
        );
    }

    #[test]
    fn from_maps_timeout_to_network() {
        assert_eq!(
            Error::from(tdlib_error(500, "Timeout expired")),
            Error::Network
        );
    }

    #[test]
    fn from_keeps_unknown_errors() {
        let error = Error::from(tdlib_error(400, "PHONE_NUMBER_INVALID"));
        assert_eq!(
            error,
            Error::Tdlib {
                code: 400,
                message: "PHONE_NUMBER_INVALID".to_owned()
            }
        );
    }
}
