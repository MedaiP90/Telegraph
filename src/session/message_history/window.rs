// SPDX-License-Identifier: GPL-3.0-or-later

//! The loaded messages of a history, in the order of their IDs.

use std::ops::Range;

use telegraph_core::{GroupPosition, ItemLayout, LayoutContext, group_position, item_layout};

use crate::session::Message;

/// A sorted list of messages without duplicate IDs. It sends no signals.
#[derive(Debug, Default)]
pub(super) struct MessageWindow(Vec<Message>);

impl MessageWindow {
    pub(super) fn len(&self) -> usize {
        self.0.len()
    }

    pub(super) fn get(&self, position: usize) -> Option<Message> {
        self.0.get(position).cloned()
    }

    /// Returns the ID of the first message. 0 if the window is empty.
    pub(super) fn oldest_id(&self) -> i64 {
        self.0.first().map_or(0, Message::id)
    }

    /// Returns the ID of the last message. 0 if the window is empty.
    pub(super) fn newest_id(&self) -> i64 {
        self.0.last().map_or(0, Message::id)
    }

    pub(super) fn position(&self, id: i64) -> Option<usize> {
        self.0.binary_search_by_key(&id, Message::id).ok()
    }

    pub(super) fn find(&self, id: i64) -> Option<Message> {
        self.get(self.position(id)?)
    }

    pub(super) fn first_unread_id(&self) -> Option<i64> {
        self.0
            .iter()
            .find(|message| message.starts_unread())
            .map(Message::id)
    }

    /// Returns the messages that answer one of these messages of the chat.
    pub(super) fn replies_to(&self, ids: &[i64]) -> Vec<Message> {
        self.0
            .iter()
            .filter(|message| message.reply_target().is_some_and(|id| ids.contains(&id)))
            .cloned()
            .collect()
    }

    /// Returns where a message of this ID goes, and the ID of the message that is
    /// there now. That ID is `i64::MAX` at the end.
    pub(super) fn insertion_point(&self, id: i64) -> (usize, i64) {
        let position = self.0.partition_point(|message| message.id() < id);
        (position, self.0.get(position).map_or(i64::MAX, Message::id))
    }

    /// Returns `true` if the message at `position` can get the ID and stay there.
    pub(super) fn keeps_order(&self, position: usize, id: i64) -> bool {
        let after_previous = position
            .checked_sub(1)
            .is_none_or(|before| self.0[before].id() < id);
        let before_next = self.0.get(position + 1).is_none_or(|next| id < next.id());
        after_previous && before_next
    }

    /// Inserts messages that are in order and go at `position`.
    pub(super) fn insert(&mut self, position: usize, run: Vec<Message>) {
        self.0.splice(position..position, run);
    }

    pub(super) fn remove(&mut self, position: usize) -> Message {
        self.0.remove(position)
    }

    /// Returns the separators and group places of the rows and of the row before them.
    ///
    /// The separators of a row depend on the row before it. Its group place also depends
    /// on the row after it.
    pub(super) fn layouts(
        &self,
        rows: Range<usize>,
        context: LayoutContext,
    ) -> Vec<(Message, ItemLayout, GroupPosition)> {
        let entry = |index: usize| self.0.get(index).map(Message::layout_entry);
        (rows.start.saturating_sub(1)..rows.end)
            .filter_map(|index| {
                let message = self.0.get(index)?;
                let current = message.layout_entry();
                let previous = index.checked_sub(1).and_then(entry);
                let layout = item_layout(previous, current, context);
                let group = group_position(previous, current, entry(index + 1));
                Some((message.clone(), layout, group))
            })
            .collect()
    }
}
