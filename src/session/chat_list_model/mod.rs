// SPDX-License-Identifier: GPL-3.0-or-later

//! The chats of one chat list, in the order of `TDLib`.

mod imp;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};
use telegraph_core::Change;

use super::Chat;

glib::wrapper! {
    /// A sorted `gio::ListModel` of `Chat` objects.
    pub struct ChatListModel(ObjectSubclass<imp::ChatListModel>)
        @implements gio::ListModel;
}

impl Default for ChatListModel {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl ChatListModel {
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

    /// Removes all chats.
    pub fn clear(&self) {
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
        let model = ChatListModel::default();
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
