// SPDX-License-Identifier: GPL-3.0-or-later

//! The users and groups that one account knows, and the updates that change them.

use std::cell::Cell;

use gtk::glib;
use gtk::prelude::*;
use telegraph_core::tdlib::{Update, enums};
use telegraph_core::{
    BasicGroupData, ChatKind, SecretChatData, SupergroupData, UserData, UserStatus,
};

use crate::session::store::Store;
use crate::session::{BasicGroup, SecretChat, Supergroup, User};

/// Name of the `TDLib` option that has the user ID of the account.
const MY_ID_OPTION: &str = "my_id";
/// Name of the `TDLib` option that has the ID of the replies chat.
const REPLIES_CHAT_ID_OPTION: &str = "replies_bot_chat_id";

#[derive(Debug, Default)]
pub(super) struct InfoStore {
    users: Store<User>,
    basic_groups: Store<BasicGroup>,
    supergroups: Store<Supergroup>,
    secret_chats: Store<SecretChat>,
    /// User ID of the account. 0 until `TDLib` sends it.
    my_id: Cell<i64>,
    /// ID of the chat with the replies to the account. 0 until `TDLib` sends it.
    replies_chat_id: Cell<i64>,
}

impl InfoStore {
    /// Applies the update if it is about a user, a group, or the account ID.
    ///
    /// Returns the update if it is about something else.
    pub(super) fn handle_update(&self, update: Update) -> Option<Update> {
        match update {
            Update::User(change) => self.apply_user(change.user.into()),
            Update::UserStatus(change) => {
                let (status, was_online) = UserStatus::from_tdlib(&change.status);
                self.user_or_placeholder(change.user_id)
                    .apply_status(status, was_online);
            }
            Update::BasicGroup(change) => self.apply_basic_group(change.basic_group.into()),
            Update::Supergroup(change) => self.apply_supergroup(change.supergroup.into()),
            // A basic group has its member count in `updateBasicGroup`.
            Update::SupergroupFullInfo(change) => {
                if let Some(group) = self.supergroups.get(change.supergroup_id) {
                    group.set_member_count(change.supergroup_full_info.member_count);
                }
            }
            Update::SecretChat(change) => self.apply_secret_chat(change.secret_chat.into()),
            Update::Option(option) if option.name == MY_ID_OPTION => {
                self.my_id.set(integer_value(&option.value));
            }
            Update::Option(option) if option.name == REPLIES_CHAT_ID_OPTION => {
                self.replies_chat_id.set(integer_value(&option.value));
            }
            other => return Some(other),
        }
        None
    }

    pub(super) fn user(&self, id: i64) -> Option<User> {
        self.users.get(id)
    }

    /// Returns the user of the ID. An unknown ID gets a placeholder that a later update fills.
    pub(super) fn user_or_placeholder(&self, id: i64) -> User {
        self.users.get_or_insert_with(id, || {
            tracing::warn!("unknown user: using a placeholder");
            User::new(UserData {
                id,
                ..UserData::default()
            })
        })
    }

    /// Returns the user or group of a chat. An unknown ID gets a placeholder.
    pub(super) fn related_object(&self, kind: ChatKind) -> glib::Object {
        match kind {
            ChatKind::Private { user_id } => self.user_or_placeholder(user_id).upcast(),
            ChatKind::BasicGroup { basic_group_id: id } => self
                .basic_groups
                .get_or_insert_with(id, || {
                    BasicGroup::new(BasicGroupData {
                        id,
                        ..BasicGroupData::default()
                    })
                })
                .upcast(),
            ChatKind::Supergroup {
                supergroup_id: id,
                is_channel,
            } => self
                .supergroups
                .get_or_insert_with(id, || {
                    Supergroup::new(SupergroupData {
                        id,
                        is_channel,
                        ..SupergroupData::default()
                    })
                })
                .upcast(),
            ChatKind::Secret {
                secret_chat_id,
                user_id,
            } => self
                .secret_chats
                .get_or_insert_with(i64::from(secret_chat_id), || {
                    SecretChat::new(SecretChatData {
                        id: secret_chat_id,
                        user_id,
                        ..SecretChatData::default()
                    })
                })
                .upcast(),
        }
    }

    pub(super) fn my_id(&self) -> i64 {
        self.my_id.get()
    }

    pub(super) fn replies_chat_id(&self) -> i64 {
        self.replies_chat_id.get()
    }

    /// Returns the user of the account. `None` until `TDLib` sends it.
    pub(super) fn me(&self) -> Option<User> {
        self.user(self.my_id.get())
    }

    /// Forgets everything. A new client sends the data again.
    pub(super) fn clear(&self) {
        self.users.clear();
        self.basic_groups.clear();
        self.supergroups.clear();
        self.secret_chats.clear();
        self.my_id.set(0);
        self.replies_chat_id.set(0);
    }

    /// Logs how many objects the store has. It logs no user data.
    pub(super) fn log_counts(&self) {
        tracing::debug!(
            users = self.users.len(),
            basic_groups = self.basic_groups.len(),
            supergroups = self.supergroups.len(),
            secret_chats = self.secret_chats.len(),
            "info store"
        );
    }

    fn apply_user(&self, data: UserData) {
        match self.users.get(data.id) {
            Some(user) => user.apply(data),
            None => {
                self.users.get_or_insert_with(data.id, || User::new(data));
            }
        }
    }

    fn apply_basic_group(&self, data: BasicGroupData) {
        match self.basic_groups.get(data.id) {
            Some(group) => group.apply(data),
            None => {
                self.basic_groups
                    .get_or_insert_with(data.id, || BasicGroup::new(data));
            }
        }
    }

    fn apply_supergroup(&self, data: SupergroupData) {
        match self.supergroups.get(data.id) {
            Some(group) => group.apply(data),
            None => {
                self.supergroups
                    .get_or_insert_with(data.id, || Supergroup::new(data));
            }
        }
    }

    fn apply_secret_chat(&self, data: SecretChatData) {
        let id = i64::from(data.id);
        match self.secret_chats.get(id) {
            Some(chat) => chat.apply(data),
            None => {
                self.secret_chats
                    .get_or_insert_with(id, || SecretChat::new(data));
            }
        }
    }
}

/// Returns the number of an integer option. 0 for an option without a value.
fn integer_value(value: &enums::OptionValue) -> i64 {
    match value {
        enums::OptionValue::Integer(integer) => integer.value,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use telegraph_core::tdlib::types;

    use super::*;
    use crate::session::UserType;

    fn status_update(user_id: i64) -> Update {
        Update::UserStatus(types::UpdateUserStatus {
            user_id,
            status: enums::UserStatus::Offline(types::UserStatusOffline { was_online: 5 }),
        })
    }

    fn my_id_update(value: i64) -> Update {
        Update::Option(types::UpdateOption {
            name: MY_ID_OPTION.to_owned(),
            value: enums::OptionValue::Integer(types::OptionValueInteger { value }),
        })
    }

    #[test]
    fn status_of_unknown_user_makes_a_placeholder() {
        let store = InfoStore::default();
        assert!(store.handle_update(status_update(7)).is_none());
        let user = store.user(7).expect("the update makes a placeholder");
        assert_eq!(user.was_online(), 5);
        assert_eq!(user.user_type(), UserType::Unknown);
    }

    #[test]
    fn user_data_fills_the_placeholder_in_place() {
        let store = InfoStore::default();
        let placeholder = store.user_or_placeholder(7);
        store.apply_user(UserData {
            id: 7,
            first_name: "Ada".to_owned(),
            ..UserData::default()
        });
        assert_eq!(placeholder.first_name(), "Ada");
        assert_eq!(store.user(7), Some(placeholder));
    }

    #[test]
    fn group_data_updates_the_same_object() {
        let store = InfoStore::default();
        let data = BasicGroupData {
            id: 3,
            member_count: 1,
            ..BasicGroupData::default()
        };
        store.apply_basic_group(data.clone());
        let group = store.basic_groups.get(3).expect("the store has the group");
        store.apply_basic_group(BasicGroupData {
            member_count: 2,
            ..data
        });
        assert_eq!(group.member_count(), 2);
    }

    #[test]
    fn me_is_the_user_of_the_my_id_option() {
        let store = InfoStore::default();
        let user = store.user_or_placeholder(7);
        assert!(store.me().is_none());
        assert!(store.handle_update(my_id_update(7)).is_none());
        assert_eq!(store.me(), Some(user));
        store.clear();
        assert!(store.me().is_none());
        assert!(store.user(7).is_none());
    }

    #[test]
    fn other_updates_come_back() {
        let store = InfoStore::default();
        let update = Update::Option(types::UpdateOption {
            name: "version".to_owned(),
            value: enums::OptionValue::Empty,
        });
        assert_eq!(store.handle_update(update.clone()), Some(update));
    }
}
