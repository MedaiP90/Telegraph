// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks of the new password form. This module has no widgets.

/// Result of the check of the two new password entries.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NewPassword {
    /// At least one entry is empty.
    Incomplete,
    /// The entries are not equal.
    Mismatch,
    /// The password can go to `TDLib`.
    Valid,
}

/// Checks the new password and its repetition.
pub fn check_new_password(password: &str, repeated: &str) -> NewPassword {
    if password.is_empty() || repeated.is_empty() {
        NewPassword::Incomplete
    } else if password == repeated {
        NewPassword::Valid
    } else {
        NewPassword::Mismatch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_new_password_accepts_two_equal_entries() {
        assert_eq!(check_new_password("secret", "secret"), NewPassword::Valid);
    }

    #[test]
    fn check_new_password_rejects_different_entries() {
        for repeated in ["Secret", "secret ", "other"] {
            assert_eq!(
                check_new_password("secret", repeated),
                NewPassword::Mismatch,
                "repeated {repeated:?}"
            );
        }
    }

    #[test]
    fn check_new_password_rejects_an_empty_entry() {
        for (password, repeated) in [("", ""), ("secret", ""), ("", "secret")] {
            assert_eq!(
                check_new_password(password, repeated),
                NewPassword::Incomplete,
                "entries {password:?} and {repeated:?}"
            );
        }
    }
}
