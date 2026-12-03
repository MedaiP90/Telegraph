// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `ChatFolder`.

use std::cell::{Cell, RefCell};

use gtk::glib;
use gtk::glib::prelude::*;
use gtk::glib::subclass::prelude::*;
use telegraph_core::ChatListId;

#[derive(Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::ChatFolder)]
pub struct ChatFolder {
    /// The chat list of the folder. `ChatFolder::new` sets it.
    pub(super) list: Cell<Option<ChatListId>>,
    #[property(get, set)]
    title: RefCell<String>,
    /// Emoji of the folder icon.
    #[property(get, set)]
    icon: RefCell<String>,
    /// Number of unread chats of the folder.
    #[property(get, set)]
    unread_count: Cell<i32>,
    /// All unread chats of the folder are muted.
    #[property(get, set)]
    is_unread_muted: Cell<bool>,
}

#[glib::object_subclass]
impl ObjectSubclass for ChatFolder {
    const NAME: &'static str = "TelegraphChatFolder";
    type Type = super::ChatFolder;
}

#[glib::derived_properties]
impl ObjectImpl for ChatFolder {}
