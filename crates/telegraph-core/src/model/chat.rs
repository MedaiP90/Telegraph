// SPDX-License-Identifier: GPL-3.0-or-later

//! The data of a chat, converted from the `TDLib` types.

use std::collections::HashMap;

use tdlib_rs::{enums, types};

use super::chat_list::{ChatListId, ChatPosition};

/// The data of one chat. IDs that are 0 mean "none".
#[derive(Clone, Debug, Default, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent flags of the TDLib chat"
)]
pub struct ChatData {
    /// Chat identifier.
    pub id: i64,
    /// Type of the chat and the identifier of the related object.
    pub kind: ChatKind,
    /// Title.
    pub title: String,
    /// File identifier of the small chat photo.
    pub photo: i32,
    /// Identifier of the accent color.
    pub accent_color_id: i32,
    /// What members can do in the chat.
    pub permissions: types::ChatPermissions,
    /// Summary of the last message.
    pub last_message: Option<MessagePreviewData>,
    /// Place of the chat in each list that has it.
    pub positions: HashMap<ChatListId, ChatPosition>,
    /// Number of unread messages.
    pub unread_count: i32,
    /// Number of unread messages that mention the account.
    pub unread_mention_count: i32,
    /// Number of messages with unread reactions.
    pub unread_reaction_count: i32,
    /// Identifier of the last incoming message that the account read.
    pub last_read_inbox_id: i64,
    /// Identifier of the last outgoing message that the other side read.
    pub last_read_outbox_id: i64,
    /// The user marked the chat as unread.
    pub is_marked_as_unread: bool,
    /// Notification settings of this chat.
    pub notification_settings: NotificationSettings,
    /// Mute time of the notification scope of the chat, in seconds.
    pub scope_mute_for: i32,
    /// Text of the draft. Empty if there is no text draft.
    pub draft: String,
    /// `TDLib` can translate the messages.
    pub is_translatable: bool,
    /// Members cannot copy or forward the content.
    pub has_protected_content: bool,
    /// Number of members who are online. 0 if unknown.
    pub online_member_count: i32,
    /// The user wants to see the chat as topics.
    pub view_as_topics: bool,
    /// Block list that has the chat.
    pub block_list: BlockList,
}

/// Type of a chat.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChatKind {
    /// Chat with one user.
    Private {
        /// The other user.
        user_id: i64,
    },
    /// Basic group.
    BasicGroup {
        /// Basic group identifier.
        basic_group_id: i64,
    },
    /// Supergroup or channel.
    Supergroup {
        /// Supergroup identifier.
        supergroup_id: i64,
        /// It is a channel.
        is_channel: bool,
    },
    /// End-to-end encrypted chat.
    Secret {
        /// Secret chat identifier.
        secret_chat_id: i32,
        /// The other user.
        user_id: i64,
    },
}

/// Group of chats that share default notification settings.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum NotificationScope {
    /// Private and secret chats.
    PrivateChats,
    /// Basic groups and supergroups.
    GroupChats,
    /// Channels.
    ChannelChats,
}

/// The mute settings of one chat.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct NotificationSettings {
    /// Use the mute time of the scope and ignore `mute_for`.
    pub use_default_mute_for: bool,
    /// Time left before the chat has sound again, in seconds.
    pub mute_for: i32,
}

/// Block list of a chat.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BlockList {
    /// Not blocked.
    #[default]
    None,
    /// Blocked.
    Main,
    /// Only hidden from the stories.
    Stories,
}

/// What the chat list shows about the last message.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MessagePreviewData {
    /// Message identifier.
    pub id: i64,
    /// Who sent the message.
    pub sender: MessageSender,
    /// Message text or caption. Empty for content without text.
    // ponytail: M2-05 replaces this with a summary for each content type.
    pub text: String,
    /// Time of the message as a Unix timestamp.
    pub date: i64,
    /// The account sent the message.
    pub is_outgoing: bool,
    /// Progress of an outgoing message.
    pub send_state: SendState,
}

/// Sender of a message.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MessageSender {
    /// A user.
    User(i64),
    /// A chat, for example a channel or an anonymous administrator.
    Chat(i64),
}

/// Progress of an outgoing message.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SendState {
    /// Telegram has the message.
    #[default]
    Sent,
    /// The message is on its way.
    Pending,
    /// The message could not be sent.
    Failed,
}

impl Default for ChatKind {
    fn default() -> Self {
        Self::Private { user_id: 0 }
    }
}

impl Default for MessageSender {
    fn default() -> Self {
        Self::User(0)
    }
}

impl ChatKind {
    /// Returns the notification scope of the chat.
    #[must_use]
    pub fn notification_scope(self) -> NotificationScope {
        match self {
            Self::Private { .. } | Self::Secret { .. } => NotificationScope::PrivateChats,
            Self::Supergroup {
                is_channel: true, ..
            } => NotificationScope::ChannelChats,
            Self::BasicGroup { .. } | Self::Supergroup { .. } => NotificationScope::GroupChats,
        }
    }
}

impl ChatData {
    /// Returns `true` if the chat sends no notification now.
    #[must_use]
    pub fn is_muted(&self) -> bool {
        let settings = self.notification_settings;
        let mute_for = if settings.use_default_mute_for {
            self.scope_mute_for
        } else {
            settings.mute_for
        };
        mute_for > 0
    }
}

impl From<types::Chat> for ChatData {
    /// `scope_mute_for` stays 0: only the application knows the scope settings.
    fn from(chat: types::Chat) -> Self {
        Self {
            id: chat.id,
            kind: ChatKind::from(&chat.r#type),
            title: chat.title,
            photo: photo_file_id(chat.photo.as_ref()),
            accent_color_id: chat.accent_color_id,
            permissions: chat.permissions,
            last_message: chat.last_message.as_ref().map(MessagePreviewData::from),
            positions: positions_by_list(&chat.positions),
            unread_count: chat.unread_count,
            unread_mention_count: chat.unread_mention_count,
            unread_reaction_count: chat.unread_reaction_count,
            last_read_inbox_id: chat.last_read_inbox_message_id,
            last_read_outbox_id: chat.last_read_outbox_message_id,
            is_marked_as_unread: chat.is_marked_as_unread,
            notification_settings: NotificationSettings::from(&chat.notification_settings),
            scope_mute_for: 0,
            draft: draft_text(chat.draft_message.as_ref()),
            is_translatable: chat.is_translatable,
            has_protected_content: chat.has_protected_content,
            online_member_count: 0,
            view_as_topics: chat.view_as_topics,
            block_list: BlockList::from(chat.block_list.as_ref()),
        }
    }
}

impl From<&enums::ChatType> for ChatKind {
    fn from(kind: &enums::ChatType) -> Self {
        match kind {
            enums::ChatType::Private(private) => Self::Private {
                user_id: private.user_id,
            },
            enums::ChatType::BasicGroup(group) => Self::BasicGroup {
                basic_group_id: group.basic_group_id,
            },
            enums::ChatType::Supergroup(group) => Self::Supergroup {
                supergroup_id: group.supergroup_id,
                is_channel: group.is_channel,
            },
            enums::ChatType::Secret(secret) => Self::Secret {
                secret_chat_id: secret.secret_chat_id,
                user_id: secret.user_id,
            },
        }
    }
}

impl From<&enums::NotificationSettingsScope> for NotificationScope {
    fn from(scope: &enums::NotificationSettingsScope) -> Self {
        match scope {
            enums::NotificationSettingsScope::PrivateChats => Self::PrivateChats,
            enums::NotificationSettingsScope::GroupChats => Self::GroupChats,
            enums::NotificationSettingsScope::ChannelChats => Self::ChannelChats,
        }
    }
}

impl From<&types::ChatNotificationSettings> for NotificationSettings {
    fn from(settings: &types::ChatNotificationSettings) -> Self {
        Self {
            use_default_mute_for: settings.use_default_mute_for,
            mute_for: settings.mute_for,
        }
    }
}

impl From<Option<&enums::BlockList>> for BlockList {
    fn from(list: Option<&enums::BlockList>) -> Self {
        match list {
            None => Self::None,
            Some(enums::BlockList::Main) => Self::Main,
            Some(enums::BlockList::Stories) => Self::Stories,
        }
    }
}

impl From<&types::Message> for MessagePreviewData {
    fn from(message: &types::Message) -> Self {
        Self {
            id: message.id,
            sender: match &message.sender_id {
                enums::MessageSender::User(user) => MessageSender::User(user.user_id),
                enums::MessageSender::Chat(chat) => MessageSender::Chat(chat.chat_id),
            },
            text: content_text(&message.content).to_owned(),
            date: i64::from(message.date),
            is_outgoing: message.is_outgoing,
            send_state: match &message.sending_state {
                None => SendState::Sent,
                Some(enums::MessageSendingState::Pending(_)) => SendState::Pending,
                Some(enums::MessageSendingState::Failed(_)) => SendState::Failed,
            },
        }
    }
}

/// Returns the file identifier of the small photo. 0 if the chat has no photo.
#[must_use]
pub fn photo_file_id(photo: Option<&types::ChatPhotoInfo>) -> i32 {
    photo.map_or(0, |photo| photo.small.id)
}

/// Indexes the positions by list. It drops the positions with order 0.
#[must_use]
pub fn positions_by_list(positions: &[types::ChatPosition]) -> HashMap<ChatListId, ChatPosition> {
    positions
        .iter()
        .filter(|position| position.order != 0)
        .map(|position| {
            (
                ChatListId::from(&position.list),
                ChatPosition::from(position),
            )
        })
        .collect()
}

/// Returns the text of the draft. Empty for no draft or a draft without text.
#[must_use]
pub fn draft_text(draft: Option<&types::DraftMessage>) -> String {
    match draft.map(|draft| &draft.input_message_text) {
        Some(enums::InputMessageContent::InputMessageText(input)) => input.text.text.clone(),
        _ => String::new(),
    }
}

fn content_text(content: &enums::MessageContent) -> &str {
    use enums::MessageContent as Content;

    match content {
        Content::MessageText(message) => &message.text.text,
        Content::MessageAnimation(message) => &message.caption.text,
        Content::MessageAudio(message) => &message.caption.text,
        Content::MessageDocument(message) => &message.caption.text,
        Content::MessagePhoto(message) => &message.caption.text,
        Content::MessageVideo(message) => &message.caption.text,
        Content::MessageVoiceNote(message) => &message.caption.text,
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SUPERGROUP: ChatKind = ChatKind::Supergroup {
        supergroup_id: 1,
        is_channel: false,
    };

    fn position(list: enums::ChatList, order: i64) -> types::ChatPosition {
        types::ChatPosition {
            list,
            order,
            is_pinned: true,
            source: None,
        }
    }

    #[test]
    fn mute_uses_the_scope_only_with_the_default_setting() {
        let mut data = ChatData {
            scope_mute_for: 60,
            ..ChatData::default()
        };
        assert!(!data.is_muted());
        data.notification_settings.use_default_mute_for = true;
        assert!(data.is_muted());
        data.scope_mute_for = 0;
        data.notification_settings.mute_for = 60;
        assert!(!data.is_muted());
    }

    #[test]
    fn each_kind_has_a_notification_scope() {
        let channel = ChatKind::Supergroup {
            supergroup_id: 1,
            is_channel: true,
        };
        let secret = ChatKind::Secret {
            secret_chat_id: 1,
            user_id: 2,
        };
        let basic = ChatKind::BasicGroup { basic_group_id: 1 };
        assert_eq!(
            ChatKind::default().notification_scope(),
            NotificationScope::PrivateChats
        );
        assert_eq!(secret.notification_scope(), NotificationScope::PrivateChats);
        assert_eq!(basic.notification_scope(), NotificationScope::GroupChats);
        assert_eq!(
            SUPERGROUP.notification_scope(),
            NotificationScope::GroupChats
        );
        assert_eq!(
            channel.notification_scope(),
            NotificationScope::ChannelChats
        );
    }

    #[test]
    fn positions_skip_order_zero() {
        let positions = positions_by_list(&[
            position(enums::ChatList::Main, 5),
            position(enums::ChatList::Archive, 0),
        ]);
        assert_eq!(
            positions,
            HashMap::from([(
                ChatListId::Main,
                ChatPosition {
                    order: 5,
                    is_pinned: true
                }
            )])
        );
    }

    #[test]
    fn draft_text_is_empty_without_a_draft() {
        assert_eq!(draft_text(None), "");
    }
}
