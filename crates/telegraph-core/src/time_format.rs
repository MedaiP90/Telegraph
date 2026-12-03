// SPDX-License-Identifier: GPL-3.0-or-later

//! Chooses how the chat list shows the time of a message.

const SECONDS_PER_DAY: i64 = 24 * 60 * 60;
const DAYS_PER_WEEK: i64 = 7;

/// A moment and the UTC offset of the local time zone at that moment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LocalInstant {
    /// Unix timestamp in seconds.
    pub unix: i64,
    /// Difference between local time and UTC, in seconds.
    pub utc_offset: i64,
}

/// What to show of the time of a message.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TimeStyle {
    /// Hour and minute: the message is from today.
    Clock,
    /// Day of the week: the message is from the last six days.
    Weekday,
    /// Date: the message is older.
    Date,
}

impl LocalInstant {
    /// Number of the local calendar day.
    pub(crate) fn day(self) -> i64 {
        (self.unix + self.utc_offset).div_euclid(SECONDS_PER_DAY)
    }
}

/// Returns the style for a message of time `then`. A time after `now` counts as today.
#[must_use]
pub fn time_style(then: LocalInstant, now: LocalInstant) -> TimeStyle {
    match now.day() - then.day() {
        ..=0 => TimeStyle::Clock,
        days if days < DAYS_PER_WEEK => TimeStyle::Weekday,
        _ => TimeStyle::Date,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2027-01-01 00:00:00 UTC.
    const NEW_YEAR: i64 = 1_798_761_600;

    fn at(unix: i64) -> LocalInstant {
        LocalInstant {
            unix,
            utc_offset: 0,
        }
    }

    #[test]
    fn midnight_ends_today() {
        let now = at(NEW_YEAR + 60);
        assert_eq!(time_style(at(NEW_YEAR), now), TimeStyle::Clock);
        assert_eq!(time_style(at(NEW_YEAR - 1), now), TimeStyle::Weekday);
    }

    #[test]
    fn the_week_ends_after_six_days_also_across_new_year() {
        let now = at(NEW_YEAR + 60);
        let six_days_ago = at(NEW_YEAR - 6 * SECONDS_PER_DAY);
        let seven_days_ago = at(NEW_YEAR - 6 * SECONDS_PER_DAY - 1);
        assert_eq!(time_style(six_days_ago, now), TimeStyle::Weekday);
        assert_eq!(time_style(seven_days_ago, now), TimeStyle::Date);
    }

    #[test]
    fn the_local_offset_moves_midnight() {
        let east = |unix| LocalInstant {
            unix,
            utc_offset: 3600,
        };
        // 23:30 UTC is already the next day one hour to the east.
        assert_eq!(
            time_style(east(NEW_YEAR - 1800), east(NEW_YEAR + 60)),
            TimeStyle::Clock
        );
    }

    #[test]
    fn a_time_in_the_future_is_today() {
        assert_eq!(
            time_style(at(NEW_YEAR + SECONDS_PER_DAY), at(NEW_YEAR)),
            TimeStyle::Clock
        );
    }
}
