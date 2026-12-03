// SPDX-License-Identifier: GPL-3.0-or-later

//! The loaded messages of a history, in the order of their IDs.

use std::ops::Range;

use telegraph_core::{ItemLayout, LayoutContext, item_layout};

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

    /// Returns the separators of the rows. A row depends on the row before it.
    pub(super) fn layouts(
        &self,
        rows: Range<usize>,
        context: LayoutContext,
    ) -> Vec<(Message, ItemLayout)> {
        rows.filter_map(|index| {
            let message = self.0.get(index)?;
            let previous = index
                .checked_sub(1)
                .and_then(|before| self.0.get(before))
                .map(Message::layout_entry);
            let layout = item_layout(previous, message.layout_entry(), context);
            Some((message.clone(), layout))
        })
        .collect()
    }
}
