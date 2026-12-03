// SPDX-License-Identifier: GPL-3.0-or-later

//! Chooses which message rows start with a separator.
//!
//! A separator is part of its message row, not a list item (D-024). The layout of a row
//! depends only on the row before it. After a change, compute again only the changed
//! rows and the row after them.

use crate::model::chat::MessageSender;
use crate::time_format::LocalInstant;

/// What the layout needs to know about one message.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LayoutEntry {
    /// Message identifier.
    pub id: i64,
    /// Time of the message in the local time zone.
    pub sent: LocalInstant,
    /// Who sent the message.
    pub sender: MessageSender,
    /// The message tells about an event in the chat.
    pub is_service: bool,
}

/// The separators above one message.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ItemLayout {
    /// The row starts with a date separator.
    pub starts_day: bool,
    /// The row starts with the "Unread messages" separator.
    pub starts_unread: bool,
}

/// The facts of a history that have an effect on the layout.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LayoutContext {
    /// Messages with this identifier or a higher one are unread. 0 if all are read.
    pub unread_from_id: i64,
    /// The history has messages before the first loaded one.
    pub has_older: bool,
}

/// Returns the layout of `current`, which comes after `previous`.
#[must_use]
pub fn item_layout(
    previous: Option<LayoutEntry>,
    current: LayoutEntry,
    context: LayoutContext,
) -> ItemLayout {
    let starts_day = previous.is_none_or(|previous| previous.sent.day() != current.sent.day());
    let from = context.unread_from_id;
    // Without the message before it, only the start of the chat is a sure first unread.
    let starts_unread = from != 0
        && current.id >= from
        && previous.map_or(!context.has_older, |previous| previous.id < from);
    ItemLayout {
        starts_day,
        starts_unread,
    }
}

/// Returns the layout of each message. The messages must be in the order of their IDs.
#[must_use]
pub fn layout_items(entries: &[LayoutEntry], context: LayoutContext) -> Vec<ItemLayout> {
    let mut previous = None;
    entries
        .iter()
        .map(|&entry| item_layout(previous.replace(entry), entry, context))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use proptest::prelude::*;

    use super::*;

    const HOUR: i64 = 60 * 60;
    const DAY: i64 = 24 * HOUR;

    fn entry(id: i64, unix: i64, utc_offset: i64) -> LayoutEntry {
        LayoutEntry {
            id,
            sent: LocalInstant { unix, utc_offset },
            sender: MessageSender::default(),
            is_service: false,
        }
    }

    fn from_start(unread_from_id: i64) -> LayoutContext {
        LayoutContext {
            unread_from_id,
            has_older: false,
        }
    }

    #[test]
    fn the_local_offset_decides_the_day() {
        let times = [DAY - 2 * HOUR, DAY - 1];
        let starts = |utc_offset| {
            let entries = [
                entry(1, times[0], utc_offset),
                entry(2, times[1], utc_offset),
            ];
            layout_items(&entries, from_start(0))[1].starts_day
        };
        assert!(!starts(0));
        assert!(starts(HOUR));
    }

    #[test]
    fn the_unread_separator_waits_for_the_message_before_it() {
        let entries = [entry(5, 0, 0)];
        let window = |has_older| LayoutContext {
            unread_from_id: 5,
            has_older,
        };
        assert!(!layout_items(&entries, window(true))[0].starts_unread);
        assert!(layout_items(&entries, window(false))[0].starts_unread);
    }

    /// Messages in the order of their IDs, with times that do not decrease.
    fn entries() -> impl Strategy<Value = Vec<LayoutEntry>> {
        (
            prop::collection::vec(0..2 * DAY, 1..30),
            -12 * HOUR..14 * HOUR,
        )
            .prop_map(|(gaps, utc_offset)| {
                let mut unix = 0;
                (1..)
                    .zip(gaps)
                    .map(|(id, gap)| {
                        unix += gap;
                        entry(id, unix, utc_offset)
                    })
                    .collect()
            })
    }

    proptest! {
        #[test]
        fn a_date_separator_marks_each_day_boundary(entries in entries()) {
            let layout = layout_items(&entries, from_start(0));
            let days: BTreeSet<i64> = entries.iter().map(|entry| entry.sent.day()).collect();
            let separators = layout.iter().filter(|item| item.starts_day).count();
            prop_assert_eq!(separators, days.len());
            for (pair, item) in entries.windows(2).zip(&layout[1..]) {
                prop_assert_eq!(item.starts_day, pair[0].sent.day() != pair[1].sent.day());
            }
        }

        #[test]
        fn there_is_exactly_one_unread_separator((entries, from) in entries()
            .prop_flat_map(|entries| {
                let count = i64::try_from(entries.len()).unwrap();
                (Just(entries), 1..=count)
            }))
        {
            let layout = layout_items(&entries, from_start(from));
            let marked: Vec<i64> = entries
                .iter()
                .zip(layout)
                .filter(|(_, item)| item.starts_unread)
                .map(|(entry, _)| entry.id)
                .collect();
            prop_assert_eq!(marked, vec![from]);
        }

        #[test]
        fn insertion_order_does_not_change_the_result(
            (entries, order) in entries()
                .prop_flat_map(|entries| (Just(entries.clone()), Just(entries).prop_shuffle())),
            from in 0..30_i64,
        ) {
            let context = from_start(from);
            let mut window: Vec<LayoutEntry> = Vec::new();
            let mut layout: Vec<ItemLayout> = Vec::new();
            for new in order {
                let position = window.partition_point(|entry| entry.id < new.id);
                window.insert(position, new);
                layout.insert(position, ItemLayout::default());
                for index in position..window.len().min(position + 2) {
                    let previous = index.checked_sub(1).map(|before| window[before]);
                    layout[index] = item_layout(previous, window[index], context);
                }
            }
            prop_assert_eq!(layout, layout_items(&entries, context));
        }
    }
}
