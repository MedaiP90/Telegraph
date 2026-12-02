// SPDX-License-Identifier: GPL-3.0-or-later

//! Texts of the email code page. This module has no widgets.

use gettextrs::ngettext;
use telegraph_core::EmailReset;

use crate::duration::{TimeUnit, in_largest_unit};

/// Returns the text about the wait of a reset. `None` if the reset needs no wait.
pub fn reset_wait_label(reset: EmailReset) -> Option<String> {
    let (seconds, is_pending) = match reset {
        EmailReset::Available { wait_period_secs } => (wait_period_secs, false),
        EmailReset::Pending { reset_in_secs } => (reset_in_secs, true),
    };
    if seconds == 0 {
        return None;
    }
    let (unit, count) = in_largest_unit(seconds, TimeUnit::Minute, TimeUnit::Day);
    // `xgettext` reads only literal strings, so each text needs its own `ngettext` call.
    let message = match (is_pending, unit) {
        (false, TimeUnit::Day) => ngettext(
            "The reset takes {count} day.",
            "The reset takes {count} days.",
            count,
        ),
        (false, TimeUnit::Hour) => ngettext(
            "The reset takes {count} hour.",
            "The reset takes {count} hours.",
            count,
        ),
        (false, TimeUnit::Minute | TimeUnit::Second) => ngettext(
            "The reset takes {count} minute.",
            "The reset takes {count} minutes.",
            count,
        ),
        (true, TimeUnit::Day) => ngettext(
            "The email address resets in {count} day.",
            "The email address resets in {count} days.",
            count,
        ),
        (true, TimeUnit::Hour) => ngettext(
            "The email address resets in {count} hour.",
            "The email address resets in {count} hours.",
            count,
        ),
        (true, TimeUnit::Minute | TimeUnit::Second) => ngettext(
            "The email address resets in {count} minute.",
            "The email address resets in {count} minutes.",
            count,
        ),
    };
    Some(message.replace("{count}", &count.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_wait_label_uses_the_largest_unit() {
        for (seconds, duration) in [
            (1, "1 minute."),
            (61, "2 minutes."),
            (3600, "1 hour."),
            (86_400, "1 day."),
            (604_800, "7 days."),
        ] {
            let reset = EmailReset::Available {
                wait_period_secs: seconds,
            };
            let label = reset_wait_label(reset).unwrap_or_default();
            assert!(label.ends_with(duration), "{seconds} s gives {label:?}");
        }
    }

    #[test]
    fn reset_wait_label_tells_that_a_reset_is_pending() {
        let reset = EmailReset::Pending {
            reset_in_secs: 7200,
        };
        assert_eq!(
            reset_wait_label(reset).as_deref(),
            Some("The email address resets in 2 hours.")
        );
    }

    #[test]
    fn reset_wait_label_is_empty_without_a_wait() {
        let reset = EmailReset::Available {
            wait_period_secs: 0,
        };
        assert_eq!(reset_wait_label(reset), None);
    }
}
