// SPDX-License-Identifier: GPL-3.0-or-later

//! The chats of one account, its chat lists, and the updates that change them.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use gtk::{gio, glib};
use telegraph_core::tdlib::{Update, types};
use telegraph_core::{
    BlockList, ChatData, ChatKind, ChatListId, ChatPosition, Draft, MessagePreviewData,
    NotificationScope, NotificationSettings, chat_folders, photo_file_id, positions_by_list,
};

use super::store::Store;
use super::{Chat, ChatFolder, ChatListModel, update_folders};

#[derive(Debug)]
pub struct ChatStore {
    chats: Store<Chat>,
    /// Made on first use. A list stays the same object until the store drops.
    lists: RefCell<HashMap<ChatListId, ChatListModel>>,
    /// Default mute time of each scope, in seconds.
    scope_mute_for: RefCell<HashMap<NotificationScope, i32>>,
    /// The folders and the Main list, in the order of the switcher.
    folders: gio::ListStore,
}

impl Default for ChatStore {
    fn default() -> Self {
        Self {
            chats: Store::default(),
            lists: RefCell::default(),
            scope_mute_for: RefCell::default(),
            folders: gio::ListStore::new::<ChatFolder>(),
        }
    }
}

impl ChatStore {
    /// Applies the update if it is about a chat or the notification scopes.
    ///
    /// `related_object` returns the user or group of a new chat.
    /// Returns the update if it is about something else.
    pub fn handle_update(
        &self,
        update: Update,
        related_object: impl FnOnce(ChatKind) -> glib::Object,
    ) -> Option<Update> {
        match update {
            Update::NewChat(new) => self.add(new.chat.into(), related_object),
            Update::ScopeNotificationSettings(change) => self.set_scope_mute_for(
                NotificationScope::from(&change.scope),
                change.notification_settings.mute_for,
            ),
            Update::ChatFolders(change) => {
                let entries = chat_folders(&change.chat_folders, change.main_chat_list_position);
                update_folders(&self.folders, &entries, |id| self.list(id));
            }
            other => {
                return self
                    .apply_profile_update(other)
                    .and_then(|update| self.apply_list_update(update))
                    .and_then(|update| self.apply_unread_update(update));
            }
        }
        None
    }

    /// Applies a change of what the chat is: name, look, and options.
    fn apply_profile_update(&self, update: Update) -> Option<Update> {
        match update {
            Update::ChatTitle(change) => {
                self.change(change.chat_id, |chat| chat.title = change.title);
            }
            Update::ChatPhoto(change) => self.change(change.chat_id, |chat| {
                chat.photo = photo_file_id(change.photo.as_ref());
            }),
            Update::ChatAccentColors(change) => self.change(change.chat_id, |chat| {
                chat.accent_color_id = change.accent_color_id;
            }),
            Update::ChatPermissions(change) => self.change(change.chat_id, |chat| {
                chat.permissions = change.permissions;
            }),
            Update::ChatIsTranslatable(change) => self.change(change.chat_id, |chat| {
                chat.is_translatable = change.is_translatable;
            }),
            Update::ChatHasProtectedContent(change) => self.change(change.chat_id, |chat| {
                chat.has_protected_content = change.has_protected_content;
            }),
            Update::ChatOnlineMemberCount(change) => self.change(change.chat_id, |chat| {
                chat.online_member_count = change.online_member_count;
            }),
            Update::ChatViewAsTopics(change) => self.change(change.chat_id, |chat| {
                chat.view_as_topics = change.view_as_topics;
            }),
            Update::ChatBlockList(change) => self.change(change.chat_id, |chat| {
                chat.block_list = BlockList::from(change.block_list.as_ref());
            }),
            other => return Some(other),
        }
        None
    }

    /// Applies a change that can move the chat in its lists.
    fn apply_list_update(&self, update: Update) -> Option<Update> {
        match update {
            Update::ChatLastMessage(change) => self.change(change.chat_id, |chat| {
                chat.last_message = change.last_message.as_ref().map(MessagePreviewData::from);
                chat.positions = positions_by_list(&change.positions);
            }),
            Update::ChatDraftMessage(change) => self.change(change.chat_id, |chat| {
                chat.draft = Draft::from_tdlib(change.draft_message.as_ref());
                chat.positions = positions_by_list(&change.positions);
            }),
            Update::ChatPosition(change) => self.change(change.chat_id, |chat| {
                set_position(chat, &change.position);
            }),
            other => return Some(other),
        }
        None
    }

    /// Applies a change of the read state or of the notifications.
    fn apply_unread_update(&self, update: Update) -> Option<Update> {
        match update {
            Update::UnreadMessageCount(change) => self
                .list(ChatListId::from(&change.chat_list))
                .set_unread_count(change.unread_count),
            Update::UnreadChatCount(change) => self
                .list(ChatListId::from(&change.chat_list))
                .set_unread_chat_counts(change.unread_count, change.unread_unmuted_count),
            Update::ChatReadInbox(change) => self.change(change.chat_id, |chat| {
                chat.last_read_inbox_id = change.last_read_inbox_message_id;
                chat.unread_count = change.unread_count;
            }),
            Update::ChatReadOutbox(change) => self.change(change.chat_id, |chat| {
                chat.last_read_outbox_id = change.last_read_outbox_message_id;
            }),
            Update::ChatUnreadMentionCount(change) => self.change(change.chat_id, |chat| {
                chat.unread_mention_count = change.unread_mention_count;
            }),
            Update::MessageMentionRead(change) => self.change(change.chat_id, |chat| {
                chat.unread_mention_count = change.unread_mention_count;
            }),
            Update::ChatUnreadReactionCount(change) => self.change(change.chat_id, |chat| {
                chat.unread_reaction_count = change.unread_reaction_count;
            }),
            Update::ChatIsMarkedAsUnread(change) => self.change(change.chat_id, |chat| {
                chat.is_marked_as_unread = change.is_marked_as_unread;
            }),
            Update::ChatNotificationSettings(change) => self.change(change.chat_id, |chat| {
                chat.notification_settings =
                    NotificationSettings::from(&change.notification_settings);
            }),
            other => return Some(other),
        }
        None
    }

    pub fn chat(&self, id: i64) -> Option<Chat> {
        self.chats.get(id)
    }

    /// Returns the model of the list. It is empty until `TDLib` puts chats in the list.
    pub fn list(&self, id: ChatListId) -> ChatListModel {
        self.lists
            .borrow_mut()
            .entry(id)
            .or_insert_with(|| ChatListModel::new(id))
            .clone()
    }

    /// Returns the folders and the Main list. It is empty until `TDLib` sends the folders.
    pub fn folders(&self) -> gio::ListStore {
        self.folders.clone()
    }

    /// Forgets the chats and empties the lists. A new client sends the data again.
    ///
    /// The list models stay, so the views that show them stay valid.
    pub fn clear(&self) {
        let lists: Vec<ChatListModel> = self.lists.borrow().values().cloned().collect();
        for list in lists {
            list.clear();
        }
        self.folders.remove_all();
        self.chats.clear();
        self.scope_mute_for.borrow_mut().clear();
    }

    pub fn len(&self) -> usize {
        self.chats.len()
    }

    fn add(&self, mut data: ChatData, related_object: impl FnOnce(ChatKind) -> glib::Object) {
        data.scope_mute_for = self.default_mute_for(data.kind.notification_scope());
        let id = data.id;
        if self.chats.get(id).is_some() {
            self.change(id, |chat| *chat = data);
            return;
        }
        let related_object = related_object(data.kind);
        let chat = self
            .chats
            .get_or_insert_with(id, || Chat::new(data, related_object));
        self.update_lists(&chat, &HashMap::new());
    }

    fn change(&self, chat_id: i64, edit: impl FnOnce(&mut ChatData)) {
        // `TDLib` sends `updateNewChat` before any other update of a chat.
        let Some(chat) = self.chats.get(chat_id) else {
            tracing::warn!("update of an unknown chat");
            return;
        };
        let old_positions = chat.positions().0;
        chat.change(edit);
        self.update_lists(&chat, &old_positions);
    }

    /// Moves the chat in each list where its position is not the same as before.
    fn update_lists(&self, chat: &Chat, old: &HashMap<ChatListId, ChatPosition>) {
        let new = chat.positions().0;
        let lists: HashSet<ChatListId> = old.keys().chain(new.keys()).copied().collect();
        for id in lists {
            if old.get(&id) != new.get(&id) {
                let order = new.get(&id).map_or(0, |position| position.order);
                self.list(id).upsert(chat, order);
            }
        }
    }

    fn default_mute_for(&self, scope: NotificationScope) -> i32 {
        self.scope_mute_for
            .borrow()
            .get(&scope)
            .copied()
            .unwrap_or_default()
    }

    fn set_scope_mute_for(&self, scope: NotificationScope, mute_for: i32) {
        self.scope_mute_for.borrow_mut().insert(scope, mute_for);
        for chat in self.chats.values() {
            if chat.notification_scope() == scope {
                chat.change(|data| data.scope_mute_for = mute_for);
            }
        }
    }
}

/// Puts one position in the chat. An order of 0 removes the chat from that list.
fn set_position(chat: &mut ChatData, position: &types::ChatPosition) {
    let list = ChatListId::from(&position.list);
    if position.order == 0 {
        chat.positions.remove(&list);
    } else {
        chat.positions.insert(list, ChatPosition::from(position));
    }
}

#[cfg(test)]
mod tests {
    use gtk::prelude::*;
    use telegraph_core::tdlib::enums;
    use telegraph_core::{ActionSender, ChatActionKind, MessageSender};

    use super::*;

    const CHAT_ID: i64 = 7;

    fn store_with_chat() -> ChatStore {
        let store = ChatStore::default();
        let data = ChatData {
            id: CHAT_ID,
            notification_settings: NotificationSettings {
                use_default_mute_for: true,
                mute_for: 0,
            },
            ..ChatData::default()
        };
        store.add(data, |_| glib::Object::new());
        store
    }

    fn position(list: enums::ChatList, order: i64) -> types::ChatPosition {
        types::ChatPosition {
            list,
            order,
            is_pinned: false,
            source: None,
        }
    }

    fn position_update(order: i64) -> Update {
        Update::ChatPosition(types::UpdateChatPosition {
            chat_id: CHAT_ID,
            position: position(enums::ChatList::Main, order),
        })
    }

    fn apply(store: &ChatStore, update: Update) {
        let rest = store.handle_update(update, |_| glib::Object::new());
        assert_eq!(rest, None);
    }

    #[test]
    fn position_update_adds_and_removes_the_chat() {
        let store = store_with_chat();
        let main = store.list(ChatListId::Main);

        apply(&store, position_update(5));
        assert_eq!(main.n_items(), 1);
        assert_eq!(main.item(0), store.chat(CHAT_ID).and_upcast());

        apply(&store, position_update(0));
        assert_eq!(main.n_items(), 0);
    }

    #[test]
    fn last_message_update_replaces_all_positions() {
        let store = store_with_chat();
        apply(&store, position_update(5));

        apply(
            &store,
            Update::ChatLastMessage(types::UpdateChatLastMessage {
                chat_id: CHAT_ID,
                last_message: None,
                positions: vec![position(enums::ChatList::Archive, 9)],
            }),
        );

        assert_eq!(store.list(ChatListId::Main).n_items(), 0);
        assert_eq!(store.list(ChatListId::Archive).n_items(), 1);
    }

    #[test]
    fn scope_settings_change_the_mute_state() {
        let store = store_with_chat();
        let chat = store.chat(CHAT_ID).expect("the store has the chat");
        assert!(!chat.is_muted());

        store.set_scope_mute_for(NotificationScope::ChannelChats, 60);
        assert!(!chat.is_muted());
        store.set_scope_mute_for(NotificationScope::PrivateChats, 60);
        assert!(chat.is_muted());
    }

    #[test]
    fn unread_message_count_goes_to_its_list() {
        let store = ChatStore::default();
        apply(
            &store,
            Update::UnreadMessageCount(types::UpdateUnreadMessageCount {
                chat_list: enums::ChatList::Archive,
                unread_count: 4,
                unread_unmuted_count: 1,
            }),
        );
        assert_eq!(store.list(ChatListId::Archive).unread_count(), 4);
        assert_eq!(store.list(ChatListId::Main).unread_count(), 0);
    }

    #[test]
    fn clear_empties_the_same_list_model() {
        let store = store_with_chat();
        let main = store.list(ChatListId::Main);
        apply(&store, position_update(5));

        store.clear();

        assert_eq!(main.n_items(), 0);
        assert_eq!(store.list(ChatListId::Main), main);
        assert!(store.chat(CHAT_ID).is_none());
    }

    #[test]
    fn update_of_an_unknown_chat_is_dropped() {
        let store = ChatStore::default();
        apply(&store, position_update(5));
        assert_eq!(store.list(ChatListId::Main).n_items(), 0);
    }

    #[test]
    fn an_action_sets_the_text_until_its_cancel() {
        let store = store_with_chat();
        let chat = store.chat(CHAT_ID).expect("the store has the chat");
        let sender = ActionSender {
            id: MessageSender::User(CHAT_ID),
            name: "Ada".to_owned(),
        };

        chat.apply_action(sender.clone(), Some(ChatActionKind::Typing));
        assert_eq!(chat.action_text(), "typing…");

        chat.apply_action(sender, None);
        assert_eq!(chat.action_text(), "");
    }

    #[test]
    fn every_property_is_readable() {
        let store = store_with_chat();
        let chat = store.chat(CHAT_ID).expect("the store has the chat");
        for property in chat.list_properties() {
            let _ = chat.property_value(property.name());
        }
    }
}
