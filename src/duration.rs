// SPDX-License-Identifier: GPL-3.0-or-later

//! Converts a wait in seconds to the unit that the user reads.

/// Unit of a duration, from the smallest to the largest.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TimeUnit {
    Second,
    Minute,
    Hour,
    Day,
}

impl TimeUnit {
    fn seconds(self) -> u32 {
        match self {
            Self::Second => 1,
            Self::Minute => 60,
            Self::Hour => 60 * 60,
            Self::Day => 24 * 60 * 60,
        }
    }
}

/// Returns the largest unit that fits in `seconds`, and the count in that unit.
///
/// The unit stays between `smallest` and `largest`. The count is rounded up and is at least 1.
pub fn in_largest_unit(seconds: u32, smallest: TimeUnit, largest: TimeUnit) -> (TimeUnit, u32) {
    let unit = [TimeUnit::Day, TimeUnit::Hour, TimeUnit::Minute]
        .into_iter()
        .find(|&unit| unit <= largest && seconds >= unit.seconds())
        .unwrap_or(TimeUnit::Second)
        .max(smallest);
    (unit, seconds.max(1).div_ceil(unit.seconds()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_largest_unit_rounds_up_in_the_largest_unit_that_fits() {
        use TimeUnit::{Day, Hour, Minute, Second};
        for (seconds, expected) in [
            (59, (Second, 59)),
            (61, (Minute, 2)),
            (3601, (Hour, 2)),
            (90_000, (Day, 2)),
        ] {
            assert_eq!(in_largest_unit(seconds, Second, Day), expected);
        }
    }

    #[test]
    fn in_largest_unit_stays_between_the_limits() {
        use TimeUnit::{Day, Hour, Minute, Second};
        assert_eq!(in_largest_unit(0, Second, Hour), (Second, 1));
        assert_eq!(in_largest_unit(30, Minute, Day), (Minute, 1));
        assert_eq!(in_largest_unit(90_000, Second, Hour), (Hour, 25));
    }
}
