// SPDX-License-Identifier: GPL-3.0-or-later

//! The chats of one chat list, in the order of `TDLib`.

mod imp;

use std::time::Duration;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};
use telegraph_core::{
    Change, ChatListId, ChatListPaging, Client, PageOutcome, Runtime, order_difference,
};

use super::Chat;

/// Time to apply the updates of the chats that the consistency check loads.
// ponytail: fixed wait. Increase it if big accounts show false differences.
const CHECK_SETTLE_TIME: Duration = Duration::from_secs(3);

glib::wrapper! {
    /// A sorted `gio::ListModel` of `Chat` objects.
    pub struct ChatListModel(ObjectSubclass<imp::ChatListModel>)
        @implements gio::ListModel;
}

impl ChatListModel {
    /// Creates the empty model of a list.
    pub fn new(id: ChatListId) -> Self {
        let model: Self = glib::Object::new();
        model.imp().id.set(Some(id));
        model
    }

    /// Asks for the next page of chats. They arrive as updates.
    ///
    /// It does nothing while a page loads or when all chats are loaded.
    pub fn load_more(&self, client: Client) {
        let mut paging = self.imp().paging.get();
        let (Some(list), Some(limit)) = (self.imp().id.get(), paging.start()) else {
            return;
        };
        self.imp().paging.set(paging);
        let model = self.downgrade();
        glib::spawn_future_local(async move {
            let request = async move { client.load_chats(list, limit).await };
            let outcome = match Runtime::global().spawn(request).await {
                Ok(result) => {
                    let outcome = PageOutcome::from(&result);
                    if let (PageOutcome::Failed, Err(error)) = (outcome, result) {
                        tracing::warn!("cannot load the chats: {error}");
                    }
                    outcome
                }
                Err(error) => {
                    tracing::warn!("load task failed: {error}");
                    PageOutcome::Failed
                }
            };
            if let Some(model) = model.upgrade() {
                model.finish_page(outcome);
            }
        });
    }

    fn finish_page(&self, outcome: PageOutcome) {
        let mut paging = self.imp().paging.get();
        paging.finish(outcome);
        self.imp().paging.set(paging);
        match outcome {
            PageOutcome::Loaded => {
                let pages = self.imp().loaded_pages.get();
                self.imp().loaded_pages.set(pages.wrapping_add(1));
                self.notify_loaded_pages();
            }
            PageOutcome::NoMore => self.notify_is_fully_loaded(),
            // No notification: a view would ask again at once.
            PageOutcome::Failed => {}
        }
    }

    /// Debug check: compares this model with the order of `TDLib` and logs the result.
    ///
    /// It loads all chats of the list. A chat that moves during the check can show as
    /// a difference, so run the check again to confirm a difference.
    pub fn check_order(&self, client: Client) {
        let Some(list) = self.imp().id.get() else {
            return;
        };
        let model = self.downgrade();
        glib::spawn_future_local(async move {
            let request = async move { client.settled_chat_ids(list, CHECK_SETTLE_TIME).await };
            match Runtime::global().spawn(request).await {
                Ok(Ok(expected)) => {
                    if let Some(model) = model.upgrade() {
                        model.log_difference(&expected);
                    }
                }
                Ok(Err(error)) => tracing::warn!("cannot check the chat list: {error}"),
                Err(error) => tracing::warn!("check task failed: {error}"),
            }
        });
    }

    /// Logs counts and indexes only: chat IDs are user data.
    fn log_difference(&self, expected: &[i64]) {
        let actual: Vec<i64> = self.imp().chats.borrow().iter().map(Chat::id).collect();
        let chats = actual.len();
        match order_difference(expected, &actual) {
            None => tracing::info!(chats, "chat list check: no differences"),
            Some(difference) => tracing::warn!(
                chats,
                expected_chats = expected.len(),
                ?difference,
                "chat list check: differences found"
            ),
        }
    }

    /// Stores the unread count that `TDLib` reports for the list.
    pub fn set_unread_count(&self, count: i32) {
        if self.imp().unread_count.replace(count) != count {
            self.notify_unread_count();
        }
    }

    /// Stores the numbers of unread chats that `TDLib` reports for the list.
    pub fn set_unread_chat_counts(&self, unread: i32, unread_unmuted: i32) {
        if self.imp().unread_chat_count.replace(unread) != unread {
            self.notify_unread_chat_count();
        }
        let is_muted = unread > 0 && unread_unmuted == 0;
        if self.imp().is_unread_muted.replace(is_muted) != is_muted {
            self.notify_is_unread_muted();
        }
    }

    /// Puts the chat at the place of its order. An order of 0 removes the chat.
    ///
    /// Do not call it from an `items-changed` handler of this model.
    pub fn upsert(&self, chat: &Chat, order: i64) {
        let change = self.imp().order.borrow_mut().upsert(chat.id(), order);
        // No borrow is held during a signal: its handlers read the model.
        match change {
            Change::Unchanged => {}
            Change::Inserted { position } => self.insert_at(position, chat),
            Change::Removed { position } => self.remove_at(position),
            Change::Moved { from, to } if from == to => {
                self.items_changed(model_index(from), 1, 1);
            }
            Change::Moved { from, to } => {
                self.remove_at(from);
                self.insert_at(to, chat);
            }
        }
    }

    /// Removes all chats and starts the paging again.
    pub fn clear(&self) {
        self.imp().paging.set(ChatListPaging::default());
        self.notify_is_fully_loaded();
        self.set_unread_count(0);
        self.set_unread_chat_counts(0, 0);
        self.imp().order.borrow_mut().clear();
        let chats = self.imp().chats.take();
        if !chats.is_empty() {
            self.items_changed(0, model_index(chats.len()), 0);
        }
    }

    fn insert_at(&self, position: usize, chat: &Chat) {
        self.imp().chats.borrow_mut().insert(position, chat.clone());
        self.items_changed(model_index(position), 0, 1);
    }

    fn remove_at(&self, position: usize) {
        // The chat drops after the borrow ends: a dropped object can run handlers.
        let removed = self.imp().chats.borrow_mut().remove(position);
        drop(removed);
        self.items_changed(model_index(position), 1, 0);
    }
}

/// Converts an index to the type of `gio::ListModel`.
fn model_index(index: usize) -> u32 {
    u32::try_from(index).expect("internal error: an account has less than u32::MAX chats")
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use telegraph_core::ChatData;

    use super::*;

    type Signals = Rc<RefCell<Vec<(u32, u32, u32)>>>;

    fn chat(id: i64) -> Chat {
        let data = ChatData {
            id,
            ..ChatData::default()
        };
        Chat::new(data, glib::Object::new())
    }

    /// A model with the chats 1, 2, 3 in this order, and the list of its next signals.
    fn model() -> (ChatListModel, Signals) {
        let model = ChatListModel::new(ChatListId::Main);
        for (id, order) in [(1, 30), (2, 20), (3, 10)] {
            model.upsert(&chat(id), order);
        }
        let signals = Signals::default();
        let list = Rc::clone(&signals);
        model.connect_items_changed(move |_, position, removed, added| {
            list.borrow_mut().push((position, removed, added));
        });
        (model, signals)
    }

    fn ids(model: &ChatListModel) -> Vec<i64> {
        (0..model.n_items())
            .filter_map(|position| model.item(position).and_downcast::<Chat>())
            .map(|chat| chat.id())
            .collect()
    }

    #[test]
    fn insert_emits_one_addition() {
        let (model, signals) = model();
        model.upsert(&chat(4), 25);
        assert_eq!(*signals.borrow(), [(1, 0, 1)]);
        assert_eq!(ids(&model), [1, 4, 2, 3]);
    }

    #[test]
    fn move_up_emits_removal_then_addition() {
        let (model, signals) = model();
        model.upsert(&chat(3), 40);
        assert_eq!(*signals.borrow(), [(2, 1, 0), (0, 0, 1)]);
        assert_eq!(ids(&model), [3, 1, 2]);
    }

    #[test]
    fn move_down_emits_removal_then_addition() {
        let (model, signals) = model();
        model.upsert(&chat(1), 5);
        assert_eq!(*signals.borrow(), [(0, 1, 0), (2, 0, 1)]);
        assert_eq!(ids(&model), [2, 3, 1]);
    }

    #[test]
    fn move_at_the_same_index_emits_one_signal() {
        let (model, signals) = model();
        model.upsert(&chat(2), 25);
        assert_eq!(*signals.borrow(), [(1, 1, 1)]);
    }

    #[test]
    fn order_zero_emits_one_removal() {
        let (model, signals) = model();
        model.upsert(&chat(2), 0);
        assert_eq!(*signals.borrow(), [(1, 1, 0)]);
        assert_eq!(ids(&model), [1, 3]);
    }

    #[test]
    fn same_order_emits_nothing() {
        let (model, signals) = model();
        model.upsert(&chat(2), 20);
        assert!(signals.borrow().is_empty());
    }

    #[test]
    fn clear_removes_all_chats_once() {
        let (model, signals) = model();
        model.clear();
        model.clear();
        assert_eq!(*signals.borrow(), [(0, 3, 0)]);
        assert_eq!(model.n_items(), 0);
    }
}
