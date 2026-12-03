// SPDX-License-Identifier: GPL-3.0-or-later

//! The requests that change or remove one chat.
//!
//! The chat lists change only when `TDLib` sends the updates.

use tdlib_rs::{enums, functions, types};

use crate::client::Client;
use crate::error::{Error, Result};
use crate::model::chat_list::ChatListId;

/// `TDLib` error code for an option that has no integer value.
const CODE_NO_VALUE: i32 = 404;

impl Client {
    /// Pins the chat at the top of the list, or removes the pin.
    ///
    /// # Errors
    ///
    /// Returns [`Error::TooManyPinnedChats`] if the list has no room for one more pin.
    /// Returns an error if `TDLib` rejects the request.
    pub async fn toggle_chat_is_pinned(
        &self,
        list: ChatListId,
        chat_id: i64,
        is_pinned: bool,
    ) -> Result<()> {
        functions::toggle_chat_is_pinned(list.into(), chat_id, is_pinned, self.id())
            .await
            .map_err(Error::from)
    }

    /// Returns the maximum number of pinned chats of the list.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request or does not know the maximum.
    pub async fn pinned_chat_limit(&self, list: ChatListId) -> Result<u32> {
        let name = pinned_limit_option(list);
        let value = functions::get_option(name.to_owned(), self.id()).await?;
        integer_option(&value).ok_or_else(|| Error::Tdlib {
            code: CODE_NO_VALUE,
            message: format!("option {name} has no value"),
        })
    }

    /// Reads all messages, mentions, and reactions of the chat, and removes the unread mark.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects one of the requests.
    pub async fn mark_chat_as_read(
        &self,
        chat_id: i64,
        last_message_id: Option<i64>,
    ) -> Result<()> {
        if let Some(message_id) = last_message_id {
            let source = Some(enums::MessageSource::ChatList);
            functions::view_messages(chat_id, vec![message_id], source, true, self.id()).await?;
        }
        functions::toggle_chat_is_marked_as_unread(chat_id, false, self.id()).await?;
        functions::read_all_chat_mentions(chat_id, self.id()).await?;
        functions::read_all_chat_reactions(chat_id, self.id()).await?;
        Ok(())
    }

    /// Puts the unread mark on the chat.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn mark_chat_as_unread(&self, chat_id: i64) -> Result<()> {
        functions::toggle_chat_is_marked_as_unread(chat_id, true, self.id())
            .await
            .map_err(Error::from)
    }

    /// Mutes the chat for a number of seconds. 0 turns the sound on.
    ///
    /// The other notification settings of the chat stay.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects a request.
    pub async fn mute_chat(&self, chat_id: i64, mute_for: i32) -> Result<()> {
        let chat = self.fetch_chat(chat_id).await?;
        let settings = with_mute_for(chat.notification_settings, mute_for);
        functions::set_chat_notification_settings(chat_id, settings, self.id())
            .await
            .map_err(Error::from)
    }

    /// Moves the chat to the list. Use it to archive a chat and to take it back.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request, for example for a chat that
    /// cannot go to the archive.
    pub async fn add_chat_to_list(&self, chat_id: i64, list: ChatListId) -> Result<()> {
        functions::add_chat_to_list(chat_id, list.into(), self.id())
            .await
            .map_err(Error::from)
    }

    /// Tells if the account can delete the chat also for the other members.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn can_delete_chat_for_all(&self, chat_id: i64) -> Result<bool> {
        Ok(self.fetch_chat(chat_id).await?.can_be_deleted_for_all_users)
    }

    /// Deletes the history and removes the chat from the lists. `revoke` deletes it
    /// also for the other side.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn delete_chat_history(&self, chat_id: i64, revoke: bool) -> Result<()> {
        functions::delete_chat_history(chat_id, true, revoke, self.id())
            .await
            .map_err(Error::from)
    }

    /// Leaves a group or a channel.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn leave_chat(&self, chat_id: i64) -> Result<()> {
        functions::leave_chat(chat_id, self.id())
            .await
            .map_err(Error::from)
    }

    /// Deletes a group or a channel for all members. Only its owner can do this.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn delete_chat(&self, chat_id: i64) -> Result<()> {
        functions::delete_chat(chat_id, self.id())
            .await
            .map_err(Error::from)
    }

    async fn fetch_chat(&self, chat_id: i64) -> Result<types::Chat> {
        let enums::Chat::Chat(chat) = functions::get_chat(chat_id, self.id()).await?;
        Ok(chat)
    }
}

/// Returns the name of the `TDLib` option that has the pin maximum of the list.
fn pinned_limit_option(list: ChatListId) -> &'static str {
    match list {
        ChatListId::Main => "pinned_chat_count_max",
        ChatListId::Archive => "pinned_archived_chat_count_max",
        ChatListId::Folder(_) => "chat_folder_chosen_chat_count_max",
    }
}

fn integer_option(value: &enums::OptionValue) -> Option<u32> {
    match value {
        enums::OptionValue::Integer(integer) => u32::try_from(integer.value).ok(),
        _ => None,
    }
}

/// Changes only the mute time. The chat then does not follow the default of its scope.
fn with_mute_for(
    mut settings: types::ChatNotificationSettings,
    mute_for: i32,
) -> types::ChatNotificationSettings {
    settings.use_default_mute_for = false;
    settings.mute_for = mute_for;
    settings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mute_changes_only_the_mute_time() {
        let settings = types::ChatNotificationSettings {
            use_default_mute_for: true,
            use_default_sound: true,
            show_preview: true,
            ..types::ChatNotificationSettings::default()
        };
        let muted = with_mute_for(settings.clone(), 3600);
        assert_eq!(
            muted,
            types::ChatNotificationSettings {
                use_default_mute_for: false,
                mute_for: 3600,
                ..settings
            }
        );
    }

    #[test]
    fn integer_option_rejects_other_values() {
        let integer = |value| enums::OptionValue::Integer(types::OptionValueInteger { value });
        assert_eq!(integer_option(&integer(5)), Some(5));
        assert_eq!(integer_option(&integer(-1)), None);
        assert_eq!(integer_option(&enums::OptionValue::Empty), None);
    }
}
