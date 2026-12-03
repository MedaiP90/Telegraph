// SPDX-License-Identifier: GPL-3.0-or-later

//! Chooses how a date separator names its day.

use crate::time_format::{LocalInstant, TimeStyle, time_style};

/// What a date separator shows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DateLabel {
    /// The word for today.
    Today,
    /// The word for yesterday.
    Yesterday,
    /// Name of the weekday: the day is one of the last six days.
    Weekday,
    /// Day and month: the day is in this year.
    DayMonth,
    /// Day, month, and year.
    Full,
}

/// Returns the label for the day of `then`. A time after `now` counts as today.
#[must_use]
pub fn date_label(then: LocalInstant, now: LocalInstant) -> DateLabel {
    match time_style(then, now) {
        TimeStyle::Clock => DateLabel::Today,
        TimeStyle::Weekday if now.day() - then.day() == 1 => DateLabel::Yesterday,
        TimeStyle::Weekday => DateLabel::Weekday,
        TimeStyle::Date if year(then.day()) == year(now.day()) => DateLabel::DayMonth,
        TimeStyle::Date => DateLabel::Full,
    }
}

/// Returns the Gregorian year of a day number. Day 0 is 1970-01-01.
fn year(day: i64) -> i64 {
    // Counts from 0000-03-01, so that a leap day is the last day of its year.
    let days = day + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // January and February belong to the next calendar year.
    year_of_era + era * 400 + i64::from(day_of_year >= 306)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: i64 = 24 * 60 * 60;
    /// 2027-01-01 00:00:00 UTC.
    const NEW_YEAR: i64 = 1_798_761_600;

    fn at(unix: i64) -> LocalInstant {
        LocalInstant {
            unix,
            utc_offset: 0,
        }
    }

    #[test]
    fn labels_change_at_midnight() {
        let now = at(NEW_YEAR + 20 * DAY);
        let label = |days_ago: i64, seconds: i64| {
            date_label(at(NEW_YEAR + (20 - days_ago) * DAY + seconds), now)
        };
        assert_eq!(label(0, 0), DateLabel::Today);
        assert_eq!(label(0, -1), DateLabel::Yesterday);
        assert_eq!(label(1, -1), DateLabel::Weekday);
        assert_eq!(label(6, 0), DateLabel::Weekday);
        assert_eq!(label(6, -1), DateLabel::DayMonth);
        assert_eq!(label(20, 0), DateLabel::DayMonth);
        assert_eq!(label(20, -1), DateLabel::Full);
    }

    #[test]
    fn the_local_offset_moves_the_day() {
        let east = |unix| LocalInstant {
            unix,
            utc_offset: 3600,
        };
        let label = date_label(east(NEW_YEAR - 1800), east(NEW_YEAR + 60));
        assert_eq!(label, DateLabel::Today);
    }

    #[test]
    fn years_follow_the_leap_rules() {
        // The day numbers of 1970-01-01, 2000-02-29, 2000-12-31, and 2001-01-01.
        for (day, expected) in [(0, 1970), (11_016, 2000), (11_322, 2000), (11_323, 2001)] {
            assert_eq!(year(day), expected, "day {day}");
        }
    }
}
