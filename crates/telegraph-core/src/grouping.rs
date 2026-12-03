// SPDX-License-Identifier: GPL-3.0-or-later

//! Joins consecutive messages of one sender into visual groups.

use crate::model::history_layout::LayoutEntry;

/// The longest pause between two messages of one group.
const MAX_GROUP_PAUSE_SECONDS: i64 = 5 * 60;

/// The place of a message in its group.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GroupPosition {
    /// Starts a group that has more messages.
    First,
    /// Has messages of the group before and after it.
    Middle,
    /// Ends a group.
    Last,
    /// Is alone in its group.
    #[default]
    Single,
}

/// Returns the place of `current` between the messages before and after it.
#[must_use]
pub fn group_position(
    previous: Option<LayoutEntry>,
    current: LayoutEntry,
    next: Option<LayoutEntry>,
) -> GroupPosition {
    let joins_previous = previous.is_some_and(|previous| are_joined(previous, current));
    let joins_next = next.is_some_and(|next| are_joined(current, next));
    match (joins_previous, joins_next) {
        (false, true) => GroupPosition::First,
        (true, true) => GroupPosition::Middle,
        (true, false) => GroupPosition::Last,
        (false, false) => GroupPosition::Single,
    }
}

/// A service message is never part of a group. A new day starts a new group.
fn are_joined(earlier: LayoutEntry, later: LayoutEntry) -> bool {
    earlier.sender == later.sender
        && !earlier.is_service
        && !later.is_service
        && earlier.sent.day() == later.sent.day()
        && later.sent.unix - earlier.sent.unix <= MAX_GROUP_PAUSE_SECONDS
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::chat::MessageSender;
    use crate::time_format::LocalInstant;

    const NOON: i64 = 12 * 60 * 60;
    const MIDNIGHT: i64 = 24 * 60 * 60;

    fn message(unix: i64) -> LayoutEntry {
        LayoutEntry {
            id: unix,
            sent: LocalInstant {
                unix,
                utc_offset: 0,
            },
            sender: MessageSender::User(1),
            is_service: false,
        }
    }

    /// Returns the positions of two messages that follow each other.
    fn pair(first: LayoutEntry, second: LayoutEntry) -> (GroupPosition, GroupPosition) {
        (
            group_position(None, first, Some(second)),
            group_position(Some(first), second, None),
        )
    }

    const JOINED: (GroupPosition, GroupPosition) = (GroupPosition::First, GroupPosition::Last);
    const APART: (GroupPosition, GroupPosition) = (GroupPosition::Single, GroupPosition::Single);

    #[test]
    fn a_pause_of_five_minutes_keeps_the_group() {
        let first = message(NOON);
        assert_eq!(pair(first, message(NOON + 300)), JOINED);
        assert_eq!(pair(first, message(NOON + 301)), APART);
    }

    #[test]
    fn another_sender_starts_a_group() {
        let other = LayoutEntry {
            sender: MessageSender::Chat(1),
            ..message(NOON + 1)
        };
        assert_eq!(pair(message(NOON), other), APART);
    }

    #[test]
    fn a_new_day_starts_a_group() {
        assert_eq!(pair(message(MIDNIGHT - 1), message(MIDNIGHT)), APART);
    }

    #[test]
    fn a_service_message_breaks_the_group() {
        let service = LayoutEntry {
            is_service: true,
            ..message(NOON + 1)
        };
        assert_eq!(pair(message(NOON), service), APART);
        assert_eq!(pair(service, message(NOON + 2)), APART);
    }

    #[test]
    fn the_message_between_two_others_is_in_the_middle() {
        let position = group_position(
            Some(message(NOON)),
            message(NOON + 1),
            Some(message(NOON + 2)),
        );
        assert_eq!(position, GroupPosition::Middle);
    }
}
