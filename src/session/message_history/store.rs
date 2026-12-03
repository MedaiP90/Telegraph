// SPDX-License-Identifier: GPL-3.0-or-later

//! The open histories of one account, and the routing of the message updates.

use std::cell::RefCell;
use std::collections::HashMap;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use telegraph_core::message_change;
use telegraph_core::tdlib::Update;

use super::MessageHistory;

/// Finds the history of a chat. It holds weak references: the views own the histories.
#[derive(Debug, Default)]
pub struct HistoryStore(RefCell<HashMap<i64, glib::WeakRef<MessageHistory>>>);

impl HistoryStore {
    /// Returns the open history of the chat. `create` makes it if no view has one.
    pub fn open(&self, chat_id: i64, create: impl FnOnce() -> MessageHistory) -> MessageHistory {
        if let Some(history) = self.get(chat_id) {
            return history;
        }
        let history = create();
        let mut histories = self.0.borrow_mut();
        histories.retain(|_, history| history.upgrade().is_some());
        histories.insert(chat_id, history.downgrade());
        // Dropped histories are not in the map, so a growing number shows a leak.
        tracing::debug!(live = histories.len(), "open histories");
        history
    }

    /// Applies a message update to the history of its chat, if that history is open.
    pub fn handle_update(&self, update: &Update) {
        let Some((chat_id, change)) = message_change(update) else {
            return;
        };
        if let Some(history) = self.get(chat_id) {
            history.apply_change(change);
        }
    }

    /// Empties and forgets the histories. Their client is closed.
    pub fn clear(&self) {
        // The borrow ends before the histories run handlers.
        let histories = self.0.take();
        for history in histories.values().filter_map(glib::WeakRef::upgrade) {
            history.imp().open_state.forget();
            history.reset();
        }
    }

    fn get(&self, chat_id: i64) -> Option<MessageHistory> {
        self.0.borrow().get(&chat_id)?.upgrade()
    }
}
