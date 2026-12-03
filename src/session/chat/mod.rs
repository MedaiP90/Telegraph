// SPDX-License-Identifier: GPL-3.0-or-later

//! The `Chat` model item and its `GObject` types.

mod imp;

use std::collections::HashMap;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use telegraph_core::{
    BlockList as BlockListData, ChatData, ChatKind, ChatListId, ChatPosition, NotificationScope,
    NotificationSettings,
};

use super::notify::notify_changed;

/// Type of a chat.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, glib::Enum)]
#[enum_type(name = "TelegraphChatType")]
pub enum ChatType {
    #[default]
    Private,
    BasicGroup,
    Supergroup,
    Channel,
    Secret,
}

/// Block list of a chat.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, glib::Enum)]
#[enum_type(name = "TelegraphBlockList")]
pub enum BlockList {
    #[default]
    None,
    Main,
    Stories,
}

/// The mute settings of one chat, as a boxed value for properties.
#[derive(Clone, Copy, Debug, Eq, PartialEq, glib::Boxed)]
#[boxed_type(name = "TelegraphChatNotificationSettings")]
pub struct ChatNotificationSettings(pub NotificationSettings);

/// The place of a chat in its lists, as a boxed value for properties.
#[derive(Clone, Debug, Default, Eq, PartialEq, glib::Boxed)]
#[boxed_type(name = "TelegraphChatPositions")]
pub struct ChatPositions(pub HashMap<ChatListId, ChatPosition>);

impl From<ChatKind> for ChatType {
    fn from(kind: ChatKind) -> Self {
        match kind {
            ChatKind::Private { .. } => Self::Private,
            ChatKind::BasicGroup { .. } => Self::BasicGroup,
            ChatKind::Supergroup {
                is_channel: false, ..
            } => Self::Supergroup,
            ChatKind::Supergroup {
                is_channel: true, ..
            } => Self::Channel,
            ChatKind::Secret { .. } => Self::Secret,
        }
    }
}

impl From<BlockListData> for BlockList {
    fn from(list: BlockListData) -> Self {
        match list {
            BlockListData::None => Self::None,
            BlockListData::Main => Self::Main,
            BlockListData::Stories => Self::Stories,
        }
    }
}

glib::wrapper! {
    /// A Telegram chat.
    pub struct Chat(ObjectSubclass<imp::Chat>);
}

impl Chat {
    /// Creates a chat from its data and the user or group that it belongs to.
    pub fn new(data: ChatData, related_object: glib::Object) -> Self {
        let chat: Self = glib::Object::new();
        chat.imp().data.replace(data);
        chat.imp()
            .related_object
            .set(related_object)
            .expect("internal error: a new chat has no related object");
        chat
    }

    /// Changes the data and notifies the properties that changed.
    pub fn change(&self, edit: impl FnOnce(&mut ChatData)) {
        // The copy keeps the cell free while `edit` runs.
        let mut new = self.imp().data.borrow().clone();
        edit(&mut new);
        let old = self.imp().data.replace(new);
        // The handlers run when `_freeze` drops, after the borrow of the data ends.
        let _freeze = self.freeze_notify();
        let new = self.imp().data.borrow();
        notify_changed(self, &profile_changes(&old, &new));
        notify_changed(self, &message_changes(&old, &new));
        notify_changed(self, &unread_changes(&old, &new));
    }

    /// Returns the notification scope that gives the default settings of the chat.
    pub fn notification_scope(&self) -> NotificationScope {
        self.imp().data.borrow().kind.notification_scope()
    }
}

/// Tells which properties of the name, look, and options changed.
fn profile_changes(old: &ChatData, new: &ChatData) -> [(&'static str, bool); 10] {
    [
        ("id", old.id != new.id),
        ("chat-type", old.kind != new.kind),
        ("title", old.title != new.title),
        ("photo", old.photo != new.photo),
        (
            "accent-color-id",
            old.accent_color_id != new.accent_color_id,
        ),
        (
            "is-translatable",
            old.is_translatable != new.is_translatable,
        ),
        (
            "has-protected-content",
            old.has_protected_content != new.has_protected_content,
        ),
        (
            "online-member-count",
            old.online_member_count != new.online_member_count,
        ),
        ("view-as-topics", old.view_as_topics != new.view_as_topics),
        ("block-list", old.block_list != new.block_list),
    ]
}

/// Tells which properties of the last message, the draft, and the lists changed.
fn message_changes(old: &ChatData, new: &ChatData) -> [(&'static str, bool); 3] {
    [
        ("positions", old.positions != new.positions),
        ("last-message", old.last_message != new.last_message),
        ("draft", old.draft != new.draft),
    ]
}

/// Tells which properties of the read state and the notifications changed.
fn unread_changes(old: &ChatData, new: &ChatData) -> [(&'static str, bool); 8] {
    [
        ("unread-count", old.unread_count != new.unread_count),
        (
            "unread-mention-count",
            old.unread_mention_count != new.unread_mention_count,
        ),
        (
            "unread-reaction-count",
            old.unread_reaction_count != new.unread_reaction_count,
        ),
        (
            "last-read-inbox-id",
            old.last_read_inbox_id != new.last_read_inbox_id,
        ),
        (
            "last-read-outbox-id",
            old.last_read_outbox_id != new.last_read_outbox_id,
        ),
        (
            "is-marked-as-unread",
            old.is_marked_as_unread != new.is_marked_as_unread,
        ),
        (
            "notification-settings",
            old.notification_settings != new.notification_settings,
        ),
        ("is-muted", old.is_muted() != new.is_muted()),
    ]
}
