// SPDX-License-Identifier: GPL-3.0-or-later

//! The `SecretChat` model item.

mod imp;

use gtk::glib;
use gtk::subclass::prelude::*;
use telegraph_core::{SecretChatData, SecretChatState as StateData};

use super::notify::notify_changed;

/// State of a secret chat.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, glib::Enum)]
#[enum_type(name = "TelegraphSecretChatState")]
pub enum SecretChatState {
    #[default]
    Pending,
    Ready,
    Closed,
}

impl From<StateData> for SecretChatState {
    fn from(state: StateData) -> Self {
        match state {
            StateData::Pending => Self::Pending,
            StateData::Ready => Self::Ready,
            StateData::Closed => Self::Closed,
        }
    }
}

glib::wrapper! {
    /// An end-to-end encrypted chat with one user.
    pub struct SecretChat(ObjectSubclass<imp::SecretChat>);
}

impl SecretChat {
    /// Creates a secret chat from its data.
    pub fn new(data: SecretChatData) -> Self {
        let chat: Self = glib::Object::new();
        chat.imp().data.replace(data);
        chat
    }

    /// Returns a copy of the data.
    pub fn data(&self) -> SecretChatData {
        self.imp().data.borrow().clone()
    }

    /// Replaces the data and notifies the properties that changed.
    pub fn apply(&self, new: SecretChatData) {
        let old = self.imp().data.replace(new);
        let changes = {
            let new = self.imp().data.borrow();
            [
                ("id", old.id != new.id),
                ("user-id", old.user_id != new.user_id),
                ("state", old.state != new.state),
                ("is-outbound", old.is_outbound != new.is_outbound),
            ]
        };
        notify_changed(self, &changes);
    }
}
