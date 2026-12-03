// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `ChatListModel`.

use std::cell::RefCell;

use gtk::glib::prelude::*;
use gtk::glib::subclass::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};
use telegraph_core::SortedIds;

use crate::session::Chat;

#[derive(Debug, Default)]
pub struct ChatListModel {
    /// The place of each chat. It changes before `chats`.
    pub(super) order: RefCell<SortedIds>,
    /// What the list model shows. It must match each `items-changed` signal.
    pub(super) chats: RefCell<Vec<Chat>>,
}

#[glib::object_subclass]
impl ObjectSubclass for ChatListModel {
    const NAME: &'static str = "TelegraphChatListModel";
    type Type = super::ChatListModel;
    type Interfaces = (gio::ListModel,);
}

impl ObjectImpl for ChatListModel {}

impl ListModelImpl for ChatListModel {
    fn item_type(&self) -> glib::Type {
        Chat::static_type()
    }

    fn n_items(&self) -> u32 {
        super::model_index(self.chats.borrow().len())
    }

    fn item(&self, position: u32) -> Option<glib::Object> {
        let chats = self.chats.borrow();
        let chat = chats.get(usize::try_from(position).ok()?)?;
        Some(chat.clone().upcast())
    }
}
