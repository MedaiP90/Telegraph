// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `ChatListModel`.

use std::cell::{Cell, RefCell};
use std::marker::PhantomData;

use gtk::glib::prelude::*;
use gtk::glib::subclass::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};
use telegraph_core::{ChatListId, ChatListPaging, SortedIds};

use crate::session::Chat;

#[derive(Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::ChatListModel)]
pub struct ChatListModel {
    /// The list of `TDLib`. `ChatListModel::new` sets it.
    pub(super) id: Cell<Option<ChatListId>>,
    /// The place of each chat. It changes before `chats`.
    pub(super) order: RefCell<SortedIds>,
    /// What the list model shows. It must match each `items-changed` signal.
    pub(super) chats: RefCell<Vec<Chat>>,
    pub(super) paging: Cell<ChatListPaging>,
    /// All chats of the list are loaded.
    #[property(get = Self::is_fully_loaded)]
    is_fully_loaded: PhantomData<bool>,
    /// Number of pages that loaded. A view then looks if it needs one more.
    #[property(get)]
    pub(super) loaded_pages: Cell<u32>,
    /// Unread messages of all chats of the list, also of the chats that are not loaded.
    #[property(get)]
    pub(super) unread_count: Cell<i32>,
    /// Unread chats of the list, also the chats that are not loaded.
    #[property(get)]
    pub(super) unread_chat_count: Cell<i32>,
    /// All unread chats of the list are muted.
    #[property(get)]
    pub(super) is_unread_muted: Cell<bool>,
}

#[glib::object_subclass]
impl ObjectSubclass for ChatListModel {
    const NAME: &'static str = "TelegraphChatListModel";
    type Type = super::ChatListModel;
    type Interfaces = (gio::ListModel,);
}

#[glib::derived_properties]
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

impl ChatListModel {
    fn is_fully_loaded(&self) -> bool {
        self.paging.get().is_fully_loaded()
    }
}
