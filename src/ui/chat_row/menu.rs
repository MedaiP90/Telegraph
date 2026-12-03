// SPDX-License-Identifier: GPL-3.0-or-later

//! The menu of a chat: which actions apply, and their items.

use gettextrs::{gettext, pgettext};
use gtk::prelude::*;
use gtk::{gio, glib};
use telegraph_core::ChatListId;

use crate::session::{BasicGroup, Chat, ChatType, MemberStatus, Supergroup};

/// Name of the action group of the chat actions.
pub const ACTION_GROUP: &str = "chat";

const HOUR_SECONDS: i32 = 60 * 60;
/// `TDLib` reads a mute time of more than 366 days as "forever".
pub const FOREVER_SECONDS: i32 = i32::MAX;

/// A command of the chat menu.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChatAction {
    Pin,
    Unpin,
    MarkRead,
    MarkUnread,
    Mute,
    Unmute,
    Archive,
    Unarchive,
    Delete,
    Leave,
}

/// The facts about a chat that decide its actions.
#[derive(Clone, Copy, Debug)]
#[expect(clippy::struct_excessive_bools, reason = "independent facts")]
pub struct ChatState {
    kind: ChatType,
    is_saved_messages: bool,
    /// Pinned in the list that shows the chat.
    is_pinned: bool,
    is_unread: bool,
    is_muted: bool,
    is_archived: bool,
    /// The account is in the group or channel.
    is_member: bool,
}

impl ChatAction {
    pub const ALL: [Self; 10] = [
        Self::Pin,
        Self::Unpin,
        Self::MarkRead,
        Self::MarkUnread,
        Self::Mute,
        Self::Unmute,
        Self::Archive,
        Self::Unarchive,
        Self::Delete,
        Self::Leave,
    ];

    /// Returns the name of the action in its group.
    pub fn name(self) -> &'static str {
        match self {
            Self::Pin => "pin",
            Self::Unpin => "unpin",
            Self::MarkRead => "mark-read",
            Self::MarkUnread => "mark-unread",
            Self::Mute => "mute",
            Self::Unmute => "unmute",
            Self::Archive => "archive",
            Self::Unarchive => "unarchive",
            Self::Delete => "delete",
            Self::Leave => "leave",
        }
    }

    /// Returns the type of the target: the chat ID, and for `Mute` also the seconds.
    pub fn target_type(self) -> &'static glib::VariantTy {
        match self {
            Self::Mute => glib::VariantTy::new("(xi)").expect("internal error: a valid type"),
            _ => glib::VariantTy::INT64,
        }
    }
}

impl ChatState {
    /// Reads the facts from the chat. `list` is the list that shows it.
    pub(super) fn of(chat: &Chat, list: ChatListId, my_id: i64) -> Self {
        let positions = chat.positions().0;
        Self {
            kind: chat.chat_type(),
            is_saved_messages: chat.chat_type() == ChatType::Private && chat.id() == my_id,
            is_pinned: positions.get(&list).is_some_and(|place| place.is_pinned),
            is_unread: chat.unread_count() > 0
                || chat.unread_mention_count() > 0
                || chat.unread_reaction_count() > 0
                || chat.is_marked_as_unread(),
            is_muted: chat.is_muted(),
            is_archived: positions.contains_key(&ChatListId::Archive),
            is_member: member_status(chat)
                .is_some_and(|status| !matches!(status, MemberStatus::Left | MemberStatus::Banned)),
        }
    }

    fn is_group_or_channel(self) -> bool {
        matches!(
            self.kind,
            ChatType::BasicGroup | ChatType::Supergroup | ChatType::Channel
        )
    }
}

/// Returns the status of the account in a group or channel. `None` for other chats.
pub fn member_status(chat: &Chat) -> Option<MemberStatus> {
    let object = chat.related_object();
    object
        .downcast_ref::<BasicGroup>()
        .map(BasicGroup::status)
        .or_else(|| object.downcast_ref::<Supergroup>().map(Supergroup::status))
}

/// Returns the actions that are valid for the chat, in the order of the menu.
pub fn available_actions(state: ChatState) -> Vec<ChatAction> {
    let pin = if state.is_pinned {
        ChatAction::Unpin
    } else {
        ChatAction::Pin
    };
    let read = if state.is_unread {
        ChatAction::MarkRead
    } else {
        ChatAction::MarkUnread
    };
    let mut actions = vec![pin, read];
    // Saved Messages sends no notification and cannot go to the archive.
    if !state.is_saved_messages {
        actions.push(if state.is_muted {
            ChatAction::Unmute
        } else {
            ChatAction::Mute
        });
        actions.push(if state.is_archived {
            ChatAction::Unarchive
        } else {
            ChatAction::Archive
        });
    }
    actions.push(if state.is_group_or_channel() && state.is_member {
        ChatAction::Leave
    } else {
        ChatAction::Delete
    });
    actions
}

/// Returns the menu of the chat. The removal of the chat has its own section.
pub(super) fn menu_model(state: ChatState, chat_id: i64) -> gio::Menu {
    let changes = gio::Menu::new();
    let removal = gio::Menu::new();
    for action in available_actions(state) {
        match action {
            ChatAction::Mute => {
                changes.append_submenu(Some(&label(action, state.kind)), &mute_menu(chat_id));
            }
            ChatAction::Delete | ChatAction::Leave => {
                append(
                    &removal,
                    &label(action, state.kind),
                    action,
                    &chat_id.to_variant(),
                );
            }
            _ => append(
                &changes,
                &label(action, state.kind),
                action,
                &chat_id.to_variant(),
            ),
        }
    }
    let menu = gio::Menu::new();
    menu.append_section(None, &changes);
    menu.append_section(None, &removal);
    menu
}

fn label(action: ChatAction, kind: ChatType) -> String {
    match action {
        ChatAction::Pin => gettext("_Pin"),
        ChatAction::Unpin => gettext("Un_pin"),
        ChatAction::MarkRead => gettext("Mark as _Read"),
        ChatAction::MarkUnread => gettext("Mark as _Unread"),
        ChatAction::Mute => gettext("_Mute"),
        ChatAction::Unmute => gettext("Un_mute"),
        ChatAction::Archive => gettext("_Archive"),
        ChatAction::Unarchive => gettext("_Unarchive"),
        ChatAction::Delete => gettext("_Delete Chat…"),
        ChatAction::Leave if kind == ChatType::Channel => gettext("_Leave Channel…"),
        ChatAction::Leave => gettext("_Leave Group…"),
    }
}

fn mute_menu(chat_id: i64) -> gio::Menu {
    let choices = [
        (pgettext("mute duration", "For 1 Hour"), HOUR_SECONDS),
        (pgettext("mute duration", "For 8 Hours"), 8 * HOUR_SECONDS),
        (pgettext("mute duration", "For 2 Days"), 48 * HOUR_SECONDS),
        (pgettext("mute duration", "Forever"), FOREVER_SECONDS),
    ];
    let menu = gio::Menu::new();
    for (label, seconds) in choices {
        append(
            &menu,
            &label,
            ChatAction::Mute,
            &(chat_id, seconds).to_variant(),
        );
    }
    menu
}

fn append(menu: &gio::Menu, label: &str, action: ChatAction, target: &glib::Variant) {
    let item = gio::MenuItem::new(Some(label), None);
    let name = format!("{ACTION_GROUP}.{}", action.name());
    item.set_action_and_target_value(Some(&name), Some(target));
    menu.append_item(&item);
}

#[cfg(test)]
mod tests {
    use super::*;

    use ChatAction::{
        Archive, Delete, Leave, MarkRead, MarkUnread, Mute, Pin, Unarchive, Unmute, Unpin,
    };

    fn state(kind: ChatType) -> ChatState {
        ChatState {
            kind,
            is_saved_messages: false,
            is_pinned: false,
            is_unread: false,
            is_muted: false,
            is_archived: false,
            is_member: true,
        }
    }

    #[test]
    fn private_and_secret_chats_can_be_deleted() {
        for kind in [ChatType::Private, ChatType::Secret] {
            assert_eq!(
                available_actions(state(kind)),
                [Pin, MarkUnread, Mute, Archive, Delete],
                "{kind:?}"
            );
        }
    }

    #[test]
    fn a_member_leaves_groups_and_channels() {
        for kind in [
            ChatType::BasicGroup,
            ChatType::Supergroup,
            ChatType::Channel,
        ] {
            assert_eq!(
                available_actions(state(kind)),
                [Pin, MarkUnread, Mute, Archive, Leave],
                "{kind:?}"
            );
        }
    }

    #[test]
    fn a_group_that_the_account_left_can_be_deleted() {
        let left = ChatState {
            is_member: false,
            ..state(ChatType::BasicGroup)
        };
        assert_eq!(available_actions(left).last(), Some(&Delete));
    }

    #[test]
    fn each_state_gives_the_opposite_action() {
        let changed = ChatState {
            is_pinned: true,
            is_unread: true,
            is_muted: true,
            is_archived: true,
            ..state(ChatType::Private)
        };
        assert_eq!(
            available_actions(changed),
            [Unpin, MarkRead, Unmute, Unarchive, Delete]
        );
    }

    #[test]
    fn saved_messages_cannot_be_muted_or_archived() {
        let saved = ChatState {
            is_saved_messages: true,
            ..state(ChatType::Private)
        };
        assert_eq!(available_actions(saved), [Pin, MarkUnread, Delete]);
    }
}
