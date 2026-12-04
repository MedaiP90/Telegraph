// SPDX-License-Identifier: GPL-3.0-or-later

//! What the account can do with a message: its menu, its link, and the copy of many.

use tdlib_rs::{enums, functions, types};

use crate::client::Client;
use crate::error::Result;
use crate::model::chat::SendState;
use crate::model::message::{MessageContentData, MessageData};
use crate::summary::Summary;

/// A command of the message menu, in the order of the menu.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuItem {
    /// Answer the message.
    Reply,
    /// Change the message.
    Edit,
    /// Put the text on the clipboard.
    CopyText,
    /// Put the address of the message on the clipboard.
    CopyLink,
    /// Pin the message in its chat.
    Pin,
    /// Remove the pin.
    Unpin,
    /// Send the message to another chat.
    Forward,
    /// Start the selection mode with this message.
    Select,
    /// Delete the message.
    Delete,
}

/// Tells if the user can select the message: it is on the server and is not an event.
#[must_use]
pub fn is_selectable(message: &MessageData) -> bool {
    let is_event = matches!(
        message.content,
        MessageContentData::Unsupported(Summary::Service(_))
    );
    message.send_state == SendState::Sent && !is_event
}

/// Returns the commands that apply to the message.
#[must_use]
pub fn menu_items(properties: &types::MessageProperties, message: &MessageData) -> Vec<MenuItem> {
    let has_text = matches!(message.content, MessageContentData::Text(..));
    let pin = if message.is_pinned {
        MenuItem::Unpin
    } else {
        MenuItem::Pin
    };
    let can_delete =
        properties.can_be_deleted_only_for_self || properties.can_be_deleted_for_all_users;
    [
        (MenuItem::Reply, properties.can_be_replied),
        // Milestone 5 adds the edit of captions.
        (MenuItem::Edit, properties.can_be_edited && has_text),
        (MenuItem::CopyText, properties.can_be_copied && has_text),
        (MenuItem::CopyLink, properties.can_get_link),
        (pin, properties.can_be_pinned),
        (MenuItem::Forward, properties.can_be_forwarded),
        (MenuItem::Select, is_selectable(message)),
        (MenuItem::Delete, can_delete),
    ]
    .into_iter()
    .filter_map(|(item, applies)| applies.then_some(item))
    .collect()
}

/// One message of a copy of many messages.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TranscriptLine {
    /// Time of the message, ready to show.
    pub time: String,
    /// Name of the sender.
    pub sender: String,
    /// Text or short description of the message.
    pub text: String,
}

/// Returns the lines as "[time] Name: text", one message after the other.
#[must_use]
pub fn transcript(lines: &[TranscriptLine]) -> String {
    let lines: Vec<String> = lines
        .iter()
        .map(|TranscriptLine { time, sender, text }| format!("[{time}] {sender}: {text}"))
        .collect();
    lines.join("\n")
}

impl Client {
    /// Returns what the account can do with the message.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn message_properties(
        &self,
        chat_id: i64,
        message_id: i64,
    ) -> Result<types::MessageProperties> {
        let enums::MessageProperties::MessageProperties(properties) =
            functions::get_message_properties(chat_id, message_id, self.id()).await?;
        Ok(properties)
    }

    /// Returns the `https` address of the message.
    ///
    /// # Errors
    ///
    /// Returns an error if the message has no address.
    pub async fn message_link(&self, chat_id: i64, message_id: i64) -> Result<String> {
        let enums::MessageLink::MessageLink(link) =
            functions::get_message_link(chat_id, message_id, 0, false, false, self.id()).await?;
        Ok(link.link)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::service::{ChatEvent, ServiceKind};

    /// The names of the properties that the menu reads.
    const FLAGS: [&str; 8] = [
        "can_be_replied",
        "can_be_edited",
        "can_be_copied",
        "can_get_link",
        "can_be_pinned",
        "can_be_forwarded",
        "can_be_deleted_only_for_self",
        "can_be_deleted_for_all_users",
    ];

    /// Bit `n` of `bits` sets flag `n`. All other properties are `false`.
    fn properties(bits: u32) -> types::MessageProperties {
        let mut value = serde_json::to_value(types::MessageProperties::default()).unwrap();
        for (index, name) in FLAGS.iter().enumerate() {
            value[name] = Value::Bool(bits & (1 << index) != 0);
        }
        serde_json::from_value(value).unwrap()
    }

    fn text_message() -> MessageData {
        let text = serde_json::from_value(json!({ "text": "Hi", "entities": [] })).unwrap();
        MessageData {
            content: MessageContentData::Text(text, None),
            ..MessageData::default()
        }
    }

    #[test]
    fn each_combination_of_properties_gives_its_items() {
        for bits in 0..1 << FLAGS.len() {
            let has = |index: u32| bits & (1 << index) != 0;
            let expected: Vec<MenuItem> = [
                (MenuItem::Reply, has(0)),
                (MenuItem::Edit, has(1)),
                (MenuItem::CopyText, has(2)),
                (MenuItem::CopyLink, has(3)),
                (MenuItem::Pin, has(4)),
                (MenuItem::Forward, has(5)),
                (MenuItem::Select, true),
                (MenuItem::Delete, has(6) || has(7)),
            ]
            .into_iter()
            .filter_map(|(item, applies)| applies.then_some(item))
            .collect();
            assert_eq!(
                menu_items(&properties(bits), &text_message()),
                expected,
                "{bits:#b}"
            );
        }
    }

    #[test]
    fn a_pinned_message_can_be_unpinned() {
        let message = MessageData {
            is_pinned: true,
            ..text_message()
        };
        let items = menu_items(&properties(u32::MAX), &message);
        assert!(items.contains(&MenuItem::Unpin) && !items.contains(&MenuItem::Pin));
    }

    #[test]
    fn only_a_text_can_be_copied_or_edited() {
        let items = menu_items(&properties(u32::MAX), &MessageData::default());
        assert!(!items.contains(&MenuItem::CopyText) && !items.contains(&MenuItem::Edit));
    }

    #[test]
    fn events_and_pending_messages_cannot_be_selected() {
        let event = MessageData {
            content: MessageContentData::Unsupported(Summary::Service(ServiceKind::Chat(
                ChatEvent::PhotoRemoved,
            ))),
            ..MessageData::default()
        };
        let pending = MessageData {
            send_state: SendState::Pending,
            ..text_message()
        };
        assert!(!is_selectable(&event));
        assert!(!is_selectable(&pending));
        assert!(is_selectable(&text_message()));
    }

    #[test]
    fn a_transcript_has_one_entry_for_each_message() {
        let line = |time: &str, sender: &str, text: &str| TranscriptLine {
            time: time.to_owned(),
            sender: sender.to_owned(),
            text: text.to_owned(),
        };
        assert_eq!(
            transcript(&[
                line("10:00", "Ada", "Hi"),
                line("10:01", "Bob", "Two\nlines")
            ]),
            "[10:00] Ada: Hi\n[10:01] Bob: Two\nlines"
        );
        assert_eq!(transcript(&[]), "");
    }
}
