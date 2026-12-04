// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `Chat`.

use std::cell::{Cell, OnceCell, RefCell};

use gtk::glib;
use gtk::glib::prelude::*;
use gtk::glib::subclass::prelude::*;
use telegraph_core::{ChatActions, ChatData};

use super::{BlockList, ChatNotificationSettings, ChatPermissions, ChatPositions, ChatType};
use crate::session::MessagePreview;

#[derive(Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::Chat)]
pub struct Chat {
    /// All properties but `related-object` read this value. `Chat::change` replaces it.
    #[property(name = "id", type = i64, get = |imp: &Self| imp.data.borrow().id)]
    // The spec name `type` is a Rust keyword, which the macro rejects.
    #[property(name = "chat-type", type = ChatType,
        get = |imp: &Self| ChatType::from(imp.data.borrow().kind),
        builder(ChatType::default()))]
    #[property(name = "title", type = String, get = |imp: &Self| imp.data.borrow().title.clone())]
    #[property(name = "photo", type = i32, get = |imp: &Self| imp.data.borrow().photo)]
    #[property(name = "accent-color-id", type = i32,
        get = |imp: &Self| imp.data.borrow().accent_color_id)]
    // The chat list shows the pin of the list that it displays.
    #[property(name = "positions", type = ChatPositions,
        get = |imp: &Self| ChatPositions(imp.data.borrow().positions.clone()))]
    #[property(name = "permissions", type = ChatPermissions,
        get = |imp: &Self| ChatPermissions(imp.data.borrow().permissions.clone()))]
    #[property(name = "last-message", type = Option<MessagePreview>, get = Self::last_message)]
    #[property(name = "unread-count", type = i32,
        get = |imp: &Self| imp.data.borrow().unread_count)]
    #[property(name = "unread-mention-count", type = i32,
        get = |imp: &Self| imp.data.borrow().unread_mention_count)]
    #[property(name = "unread-reaction-count", type = i32,
        get = |imp: &Self| imp.data.borrow().unread_reaction_count)]
    #[property(name = "last-read-inbox-id", type = i64,
        get = |imp: &Self| imp.data.borrow().last_read_inbox_id)]
    #[property(name = "last-read-outbox-id", type = i64,
        get = |imp: &Self| imp.data.borrow().last_read_outbox_id)]
    #[property(name = "is-marked-as-unread", type = bool,
        get = |imp: &Self| imp.data.borrow().is_marked_as_unread)]
    #[property(name = "notification-settings", type = ChatNotificationSettings,
        get = |imp: &Self| ChatNotificationSettings(imp.data.borrow().notification_settings))]
    #[property(name = "is-muted", type = bool, get = |imp: &Self| imp.data.borrow().is_muted())]
    #[property(name = "draft", type = String, get = Self::draft_text)]
    #[property(name = "is-translatable", type = bool,
        get = |imp: &Self| imp.data.borrow().is_translatable)]
    #[property(name = "has-protected-content", type = bool,
        get = |imp: &Self| imp.data.borrow().has_protected_content)]
    #[property(name = "online-member-count", type = i32,
        get = |imp: &Self| imp.data.borrow().online_member_count)]
    #[property(name = "view-as-topics", type = bool,
        get = |imp: &Self| imp.data.borrow().view_as_topics)]
    #[property(name = "block-list", type = BlockList,
        get = |imp: &Self| BlockList::from(imp.data.borrow().block_list),
        builder(BlockList::default()))]
    pub(super) data: RefCell<ChatData>,
    /// The `User`, `BasicGroup`, `Supergroup`, or `SecretChat` of the chat.
    #[property(get = Self::related_object, type = glib::Object)]
    pub(super) related_object: OnceCell<glib::Object>,
    /// What the members do now.
    pub(super) actions: RefCell<ChatActions>,
    /// The text of `actions`. Empty without actions.
    #[property(get)]
    pub(super) action_text: RefCell<String>,
    /// A timer removes the old actions.
    pub(super) has_action_timer: Cell<bool>,
}

impl Chat {
    fn last_message(&self) -> Option<MessagePreview> {
        self.data.borrow().last_message.clone().map(MessagePreview)
    }

    fn draft_text(&self) -> String {
        let data = self.data.borrow();
        let draft = data.draft.as_ref();
        draft.map_or_else(String::new, |draft| draft.document.text().to_owned())
    }

    fn related_object(&self) -> glib::Object {
        self.related_object
            .get()
            .cloned()
            .expect("internal error: Chat::new sets the related object")
    }
}

#[glib::object_subclass]
impl ObjectSubclass for Chat {
    const NAME: &'static str = "TelegraphChat";
    type Type = super::Chat;
}

#[glib::derived_properties]
impl ObjectImpl for Chat {}
