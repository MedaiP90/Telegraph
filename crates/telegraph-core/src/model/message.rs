// SPDX-License-Identifier: GPL-3.0-or-later

//! The data of a message and the changes that `TDLib` reports for it.

use tdlib_rs::enums::{self, Update};
use tdlib_rs::types;

use super::chat::{MessageSender, SendState};
use crate::link_preview::LinkPreviewData;
use crate::summary::{Summary, message_summary, visible_text};

/// The data of one message. IDs and dates that are 0 mean "none".
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MessageData {
    /// Message identifier. A pending message has a temporary one.
    pub id: i64,
    /// Chat of the message.
    pub chat_id: i64,
    /// Who sent the message.
    pub sender: MessageSender,
    /// Time of the message as a Unix timestamp.
    pub date: i64,
    /// Time of the last edit as a Unix timestamp.
    pub edit_date: i64,
    /// The account sent the message.
    pub is_outgoing: bool,
    /// Progress of an outgoing message.
    pub send_state: SendState,
    /// What the message contains.
    pub content: MessageContentData,
    /// The message or story that this message answers.
    pub reply_to: Option<enums::MessageReplyTo>,
    /// Where a forwarded message comes from.
    pub forward_info: Option<types::MessageForwardInfo>,
    /// Where a message of another application comes from.
    pub import_info: Option<types::MessageImportInfo>,
    /// Views, forwards, replies, and reactions.
    pub interaction_info: Option<types::MessageInteractionInfo>,
    /// Messages with the same album identifier show together.
    pub media_album_id: i64,
    /// The message is pinned in its chat.
    pub is_pinned: bool,
    /// Signature of the author of a channel post.
    pub author_signature: String,
    /// Bot that made the message for the sender.
    pub via_bot_user_id: i64,
    /// The message mentions the account and the account did not see it.
    pub contains_unread_mention: bool,
    /// Number of reactions that the account did not see.
    pub unread_reaction_count: i32,
}

/// Content of a message.
#[derive(Clone, Debug, PartialEq)]
pub enum MessageContentData {
    /// A text message.
    /// A text, and the preview of one of its links.
    Text(types::FormattedText, Option<Box<LinkPreviewData>>),
    /// A content that the application cannot show in full yet.
    Unsupported(Summary),
}

/// One change of the messages of a chat.
#[derive(Clone, Debug, PartialEq)]
#[expect(missing_docs, reason = "the fields have the names of `MessageData`")]
pub enum MessageChange {
    /// The chat has a new message.
    New(Box<MessageData>),
    /// An outgoing message was sent or failed. `TDLib` gives it a new identifier.
    Sent {
        old_id: i64,
        message: Box<MessageData>,
    },
    Content {
        id: i64,
        content: MessageContentData,
    },
    Edited {
        id: i64,
        edit_date: i64,
    },
    InteractionInfo {
        id: i64,
        info: Option<types::MessageInteractionInfo>,
    },
    Pinned {
        id: i64,
        is_pinned: bool,
    },
    /// The messages are deleted for good.
    Deleted {
        ids: Vec<i64>,
    },
    MentionRead {
        id: i64,
    },
    UnreadReactions {
        id: i64,
        count: i32,
    },
}

impl MessageData {
    /// Returns the identifier of the answered message, if it is in the same chat.
    #[must_use]
    pub fn reply_target(&self) -> Option<i64> {
        match &self.reply_to {
            Some(enums::MessageReplyTo::Message(reply))
                if reply.chat_id == self.chat_id && reply.message_id != 0 =>
            {
                Some(reply.message_id)
            }
            _ => None,
        }
    }
}

impl MessageContentData {
    /// Returns the short form of the content. It hides the text of spoilers.
    #[must_use]
    pub fn summary(&self) -> Summary {
        match self {
            Self::Text(text, _) => Summary::Text(visible_text(text)),
            Self::Unsupported(summary) => summary.clone(),
        }
    }
}

impl Default for MessageContentData {
    fn default() -> Self {
        Self::Unsupported(Summary::Unsupported)
    }
}

impl From<&enums::MessageContent> for MessageContentData {
    fn from(content: &enums::MessageContent) -> Self {
        match content {
            enums::MessageContent::MessageText(message) => {
                let preview = message.link_preview.as_ref().map(|p| Box::new(p.into()));
                Self::Text(message.text.clone(), preview)
            }
            other => Self::Unsupported(message_summary(other)),
        }
    }
}

impl From<types::Message> for MessageData {
    fn from(message: types::Message) -> Self {
        Self {
            id: message.id,
            chat_id: message.chat_id,
            sender: MessageSender::from(&message.sender_id),
            date: i64::from(message.date),
            edit_date: i64::from(message.edit_date),
            is_outgoing: message.is_outgoing,
            send_state: SendState::from(message.sending_state.as_ref()),
            content: MessageContentData::from(&message.content),
            reply_to: message.reply_to,
            forward_info: message.forward_info,
            import_info: message.import_info,
            interaction_info: message.interaction_info,
            media_album_id: message.media_album_id,
            is_pinned: message.is_pinned,
            author_signature: message.author_signature,
            via_bot_user_id: message.via_bot_user_id,
            contains_unread_mention: message.contains_unread_mention,
            unread_reaction_count: reaction_count(&message.unread_reactions),
        }
    }
}

/// Returns the chat and the change of a message update. `None` for all other updates.
///
/// A deletion that only removes messages from the `TDLib` cache is not a change.
/// `updateMessageContentOpened` changes nothing that the application shows yet.
#[must_use]
pub fn message_change(update: &Update) -> Option<(i64, MessageChange)> {
    let change = match update {
        Update::NewMessage(new) => (new.message.chat_id, MessageChange::New(boxed(&new.message))),
        Update::MessageSendSucceeded(sent) => (
            sent.message.chat_id,
            MessageChange::Sent {
                old_id: sent.old_message_id,
                message: boxed(&sent.message),
            },
        ),
        Update::MessageSendFailed(failed) => (
            failed.message.chat_id,
            MessageChange::Sent {
                old_id: failed.old_message_id,
                message: boxed(&failed.message),
            },
        ),
        Update::MessageContent(change) => (
            change.chat_id,
            MessageChange::Content {
                id: change.message_id,
                content: MessageContentData::from(&change.new_content),
            },
        ),
        Update::MessageEdited(change) => (
            change.chat_id,
            MessageChange::Edited {
                id: change.message_id,
                edit_date: i64::from(change.edit_date),
            },
        ),
        Update::MessageInteractionInfo(change) => (
            change.chat_id,
            MessageChange::InteractionInfo {
                id: change.message_id,
                info: change.interaction_info.clone(),
            },
        ),
        Update::MessageIsPinned(change) => (
            change.chat_id,
            MessageChange::Pinned {
                id: change.message_id,
                is_pinned: change.is_pinned,
            },
        ),
        Update::DeleteMessages(delete) if delete.is_permanent => (
            delete.chat_id,
            MessageChange::Deleted {
                ids: delete.message_ids.clone(),
            },
        ),
        Update::MessageMentionRead(change) => (
            change.chat_id,
            MessageChange::MentionRead {
                id: change.message_id,
            },
        ),
        Update::MessageUnreadReactions(change) => (
            change.chat_id,
            MessageChange::UnreadReactions {
                id: change.message_id,
                count: reaction_count(&change.unread_reactions),
            },
        ),
        _ => return None,
    };
    Some(change)
}

fn boxed(message: &types::Message) -> Box<MessageData> {
    Box::new(MessageData::from(message.clone()))
}

fn reaction_count(reactions: &[types::UnreadReaction]) -> i32 {
    i32::try_from(reactions.len()).unwrap_or(i32::MAX)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn update(value: Value) -> Option<(i64, MessageChange)> {
        message_change(&serde_json::from_value(value).unwrap())
    }

    fn delete(is_permanent: bool) -> Value {
        json!({
            "@type": "updateDeleteMessages", "chat_id": 7, "message_ids": [1, 2],
            "is_permanent": is_permanent, "from_cache": !is_permanent
        })
    }

    #[test]
    fn only_permanent_deletions_are_changes() {
        assert_eq!(
            update(delete(true)),
            Some((7, MessageChange::Deleted { ids: vec![1, 2] }))
        );
        assert_eq!(update(delete(false)), None);
    }

    #[test]
    fn new_content_keeps_the_text() {
        let change = update(json!({
            "@type": "updateMessageContent", "chat_id": 7, "message_id": 3,
            "new_content": { "@type": "messageText", "text": { "text": "Hi", "entities": [] } }
        }));
        let Some((7, MessageChange::Content { id: 3, content })) = change else {
            panic!("unexpected change: {change:?}");
        };
        let MessageContentData::Text(text, _) = content else {
            panic!("expected a text: {content:?}");
        };
        assert_eq!(text.text, "Hi");
    }

    #[test]
    fn only_a_reply_in_the_same_chat_has_a_target() {
        let reply = |chat_id, message_id| MessageData {
            chat_id: 7,
            reply_to: Some(enums::MessageReplyTo::Message(
                types::MessageReplyToMessage {
                    chat_id,
                    message_id,
                    quote: None,
                    checklist_task_id: 0,
                    origin: None,
                    origin_send_date: 0,
                    content: None,
                },
            )),
            ..MessageData::default()
        };
        assert_eq!(reply(7, 3).reply_target(), Some(3));
        assert_eq!(reply(8, 3).reply_target(), None);
        assert_eq!(reply(7, 0).reply_target(), None);
        assert_eq!(MessageData::default().reply_target(), None);
    }

    #[test]
    fn other_updates_are_not_message_changes() {
        let opened = json!({
            "@type": "updateMessageContentOpened", "chat_id": 7, "message_id": 3
        });
        assert_eq!(update(opened), None);
    }
}
