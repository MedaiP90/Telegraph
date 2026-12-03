// SPDX-License-Identifier: GPL-3.0-or-later

//! The chat lists of `TDLib` and the order of the chats in them.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use tdlib_rs::{enums, types};

/// Order value of a chat that is not in a list.
const NOT_IN_LIST: i64 = 0;

/// Identifies one chat list.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ChatListId {
    /// The main list.
    Main,
    /// The archive.
    Archive,
    /// A chat folder with its identifier.
    Folder(i32),
}

/// The place of one chat in one list.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ChatPosition {
    /// Sort order in the list. 0 means that the chat is not in the list.
    pub order: i64,
    /// The chat is pinned in the list.
    pub is_pinned: bool,
}

impl From<&enums::ChatList> for ChatListId {
    fn from(list: &enums::ChatList) -> Self {
        match list {
            enums::ChatList::Main => Self::Main,
            enums::ChatList::Archive => Self::Archive,
            enums::ChatList::Folder(folder) => Self::Folder(folder.chat_folder_id),
        }
    }
}

impl From<ChatListId> for enums::ChatList {
    fn from(id: ChatListId) -> Self {
        match id {
            ChatListId::Main => Self::Main,
            ChatListId::Archive => Self::Archive,
            ChatListId::Folder(chat_folder_id) => {
                Self::Folder(types::ChatListFolder { chat_folder_id })
            }
        }
    }
}

impl From<&types::ChatPosition> for ChatPosition {
    fn from(position: &types::ChatPosition) -> Self {
        Self {
            order: position.order,
            is_pinned: position.is_pinned,
        }
    }
}

/// Returns the sort key of a chat. A smaller key comes first.
///
/// `TDLib` sorts by order and then by chat identifier, both descending.
#[must_use]
pub fn sort_key(order: i64, chat_id: i64) -> impl Ord {
    (Reverse(order), Reverse(chat_id))
}

/// How the order of a list is different from the order that `TDLib` reports.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OrderDifference {
    /// Chats of `TDLib` that the list does not have.
    pub missing: usize,
    /// Chats of the list that `TDLib` does not have, and repeated chats.
    pub extra: usize,
    /// Chats of both sides that are not at the same place.
    pub misplaced: usize,
    /// Index of the first misplaced chat, without the missing and extra chats.
    pub first_misplaced: Option<usize>,
}

/// Compares the chats of a list with the chats of `TDLib`. `None` if they are equal.
#[must_use]
pub fn order_difference(expected: &[i64], actual: &[i64]) -> Option<OrderDifference> {
    if expected == actual {
        return None;
    }
    let expected_ids: HashSet<i64> = expected.iter().copied().collect();
    let mut found = HashSet::new();
    let common_actual: Vec<i64> = actual
        .iter()
        .copied()
        .filter(|id| expected_ids.contains(id) && found.insert(*id))
        .collect();
    let common_expected: Vec<i64> = expected
        .iter()
        .copied()
        .filter(|id| found.contains(id))
        .collect();
    let misplaced: Vec<usize> = common_expected
        .iter()
        .zip(&common_actual)
        .enumerate()
        .filter_map(|(index, (expected, actual))| (expected != actual).then_some(index))
        .collect();
    Some(OrderDifference {
        missing: expected.len() - common_expected.len(),
        extra: actual.len() - common_actual.len(),
        misplaced: misplaced.len(),
        first_misplaced: misplaced.first().copied(),
    })
}

/// What one change did to the indexes of a [`SortedIds`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Change {
    /// Nothing changed.
    Unchanged,
    /// A new ID is at `position`.
    Inserted {
        /// Index of the new ID.
        position: usize,
    },
    /// The ID at `position` left the list.
    Removed {
        /// Index that the ID had.
        position: usize,
    },
    /// The order of an ID changed. Remove it at `from`, then insert it at `to`.
    Moved {
        /// Index before the change.
        from: usize,
        /// Index after the change. It can be equal to `from`.
        to: usize,
    },
}

/// Chat identifiers in the order of one chat list.
#[derive(Clone, Debug, Default)]
pub struct SortedIds {
    /// `(order, chat_id)`, sorted by [`sort_key`].
    entries: Vec<(i64, i64)>,
    /// Order of each ID, to find its entry with a binary search.
    orders: HashMap<i64, i64>,
}

impl SortedIds {
    /// Puts the ID at the place of its order. An order of 0 removes the ID.
    pub fn upsert(&mut self, chat_id: i64, order: i64) -> Change {
        let old_order = self.orders.get(&chat_id).copied();
        if old_order.unwrap_or(NOT_IN_LIST) == order {
            return Change::Unchanged;
        }
        let from = old_order.map(|old| {
            let position = self
                .search(old, chat_id)
                .unwrap_or_else(|position| position);
            self.entries.remove(position);
            position
        });
        if order == NOT_IN_LIST {
            self.orders.remove(&chat_id);
            return from.map_or(Change::Unchanged, |position| Change::Removed { position });
        }
        let to = self
            .search(order, chat_id)
            .unwrap_or_else(|position| position);
        self.entries.insert(to, (order, chat_id));
        self.orders.insert(chat_id, order);
        from.map_or(Change::Inserted { position: to }, |from| Change::Moved {
            from,
            to,
        })
    }

    /// Removes the ID.
    pub fn remove(&mut self, chat_id: i64) -> Change {
        self.upsert(chat_id, NOT_IN_LIST)
    }

    /// Removes all IDs.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.orders.clear();
    }

    /// Returns the IDs from the first to the last.
    pub fn ids(&self) -> impl Iterator<Item = i64> {
        self.entries.iter().map(|&(_, chat_id)| chat_id)
    }

    fn search(&self, order: i64, chat_id: i64) -> Result<usize, usize> {
        let key = sort_key(order, chat_id);
        self.entries
            .binary_search_by(|&(order, chat_id)| sort_key(order, chat_id).cmp(&key))
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn ids(list: &SortedIds) -> Vec<i64> {
        list.ids().collect()
    }

    fn filled() -> SortedIds {
        let mut list = SortedIds::default();
        for (chat_id, order) in [(1, 30), (2, 20), (3, 10)] {
            list.upsert(chat_id, order);
        }
        list
    }

    #[test]
    fn higher_order_comes_first_then_higher_id() {
        let mut list = filled();
        assert_eq!(list.upsert(4, 20), Change::Inserted { position: 1 });
        assert_eq!(ids(&list), [1, 4, 2, 3]);
    }

    #[test]
    fn changed_order_moves_the_id() {
        let mut list = filled();
        assert_eq!(list.upsert(3, 40), Change::Moved { from: 2, to: 0 });
        assert_eq!(list.upsert(3, 5), Change::Moved { from: 0, to: 2 });
        assert_eq!(list.upsert(3, 6), Change::Moved { from: 2, to: 2 });
        assert_eq!(ids(&list), [1, 2, 3]);
    }

    #[test]
    fn order_zero_removes_the_id() {
        let mut list = filled();
        assert_eq!(list.upsert(2, 0), Change::Removed { position: 1 });
        assert_eq!(ids(&list), [1, 3]);
    }

    #[test]
    fn no_change_is_reported_as_unchanged() {
        let mut list = filled();
        assert_eq!(list.upsert(1, 30), Change::Unchanged);
        assert_eq!(list.remove(9), Change::Unchanged);
        list.clear();
        assert_eq!(list.upsert(1, 30), Change::Inserted { position: 0 });
    }

    #[test]
    fn equal_orders_have_no_difference() {
        assert_eq!(order_difference(&[1, 2, 3], &[1, 2, 3]), None);
    }

    #[test]
    fn difference_counts_each_kind() {
        assert_eq!(
            order_difference(&[1, 2, 3, 4], &[2, 1, 4, 9, 4]),
            Some(OrderDifference {
                missing: 1,
                extra: 2,
                misplaced: 2,
                first_misplaced: Some(0),
            })
        );
    }

    #[test]
    fn chat_list_converts() {
        let folder = enums::ChatList::Folder(types::ChatListFolder { chat_folder_id: 4 });
        assert_eq!(ChatListId::from(&folder), ChatListId::Folder(4));
        assert_eq!(ChatListId::from(&enums::ChatList::Main), ChatListId::Main);
        assert_eq!(
            ChatListId::from(&enums::ChatList::Archive),
            ChatListId::Archive
        );
        for id in [ChatListId::Main, ChatListId::Archive, ChatListId::Folder(4)] {
            assert_eq!(ChatListId::from(&enums::ChatList::from(id)), id);
        }
    }

    proptest! {
        /// Small ranges, so that moves, removals, and equal orders happen often.
        /// An order of 0 is a removal.
        #[test]
        fn changes_rebuild_the_sorted_list(steps in prop::collection::vec((0..8_i64, 0..6_i64), 0..80)) {
            let mut list = SortedIds::default();
            let mut mirror = Vec::new();
            let mut expected = HashMap::new();
            for (chat_id, order) in steps {
                match list.upsert(chat_id, order) {
                    Change::Unchanged => {}
                    Change::Inserted { position } => mirror.insert(position, chat_id),
                    Change::Removed { position } => {
                        prop_assert_eq!(mirror.remove(position), chat_id);
                    }
                    Change::Moved { from, to } => {
                        prop_assert_eq!(mirror.remove(from), chat_id);
                        mirror.insert(to, chat_id);
                    }
                }
                if order == NOT_IN_LIST {
                    expected.remove(&chat_id);
                } else {
                    expected.insert(chat_id, order);
                }
                let mut sorted: Vec<i64> = expected.keys().copied().collect();
                sorted.sort_by_key(|id| sort_key(expected[id], *id));
                prop_assert_eq!(&ids(&list), &sorted);
                prop_assert_eq!(&mirror, &sorted);
            }
        }
    }
}
