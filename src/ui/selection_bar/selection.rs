// SPDX-License-Identifier: GPL-3.0-or-later

//! The selected messages of the shown chat. They stay selected while their rows scroll
//! away.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::OnceLock;

use gtk::glib;
use gtk::glib::subclass::Signal;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use crate::session::Message;

const CHANGED: &str = "changed";

mod imp {
    use super::{BTreeMap, CHANGED, Message, OnceLock, RefCell, Signal, glib};
    use gtk::subclass::prelude::*;

    #[derive(Debug, Default)]
    pub struct MessageSelection {
        /// By message ID, so the order is the order in time.
        // ponytail: an edit after a reload of the history does not reach the kept object.
        pub(super) messages: RefCell<BTreeMap<i64, Message>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for MessageSelection {
        const NAME: &'static str = "TelegraphMessageSelection";
        type Type = super::MessageSelection;
    }

    impl ObjectImpl for MessageSelection {
        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| vec![Signal::builder(CHANGED).build()])
        }
    }
}

glib::wrapper! {
    /// A set of messages. The selection mode is on while it is not empty.
    pub struct MessageSelection(ObjectSubclass<imp::MessageSelection>);
}

impl Default for MessageSelection {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl MessageSelection {
    /// Selects the message, or removes it from the selection.
    pub fn toggle(&self, message: &Message) {
        let id = message.id();
        if !self.take(id) {
            self.imp().messages.borrow_mut().insert(id, message.clone());
        }
        self.emit_changed();
    }

    /// Removes a message, for example a deleted one.
    pub fn remove(&self, id: i64) {
        if self.take(id) {
            self.emit_changed();
        }
    }

    /// Ends the selection mode.
    pub fn clear(&self) {
        if !self.is_empty() {
            self.imp().messages.borrow_mut().clear();
            self.emit_changed();
        }
    }

    pub fn contains(&self, id: i64) -> bool {
        self.imp().messages.borrow().contains_key(&id)
    }

    pub fn is_empty(&self) -> bool {
        self.imp().messages.borrow().is_empty()
    }

    pub fn len(&self) -> usize {
        self.imp().messages.borrow().len()
    }

    /// Returns the selected messages, the oldest first.
    pub fn messages(&self) -> Vec<Message> {
        self.imp().messages.borrow().values().cloned().collect()
    }

    /// Calls `handler` after each change.
    pub fn connect_changed(&self, handler: impl Fn(&Self) + 'static) -> glib::SignalHandlerId {
        self.connect_closure(
            CHANGED,
            false,
            glib::closure_local!(move |selection: &Self| handler(selection)),
        )
    }

    fn take(&self, id: i64) -> bool {
        self.imp().messages.borrow_mut().remove(&id).is_some()
    }

    fn emit_changed(&self) {
        self.emit_by_name::<()>(CHANGED, &[]);
    }
}

#[cfg(test)]
mod tests {
    use telegraph_core::MessageData;

    use super::*;

    fn message(id: i64) -> Message {
        let data = MessageData {
            id,
            ..MessageData::default()
        };
        Message::new(data, None)
    }

    #[test]
    fn a_second_toggle_removes_the_message() {
        let selection = MessageSelection::default();
        selection.toggle(&message(2));
        selection.toggle(&message(1));
        let ids: Vec<i64> = selection.messages().iter().map(Message::id).collect();
        assert_eq!(ids, [1, 2]);
        selection.toggle(&message(2));
        selection.remove(1);
        assert!(selection.is_empty());
    }
}
