// SPDX-License-Identifier: GPL-3.0-or-later

//! The unsent text of a chat, which `TDLib` shares with the other devices.

use tdlib_rs::{enums, functions, types};

use crate::client::Client;
use crate::composer_document::ComposerDocument;
use crate::error::{Error, Result};
use crate::send::{ReplyTarget, input_reply};

/// A text draft of a chat. Drafts with media are not supported.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    /// The unsent text and its formats.
    pub document: ComposerDocument,
    /// The message that the text answers.
    pub reply: Option<ReplyTarget>,
}

impl Draft {
    /// Returns the draft of an input. An input without text gives no draft.
    #[must_use]
    pub fn from_input(document: ComposerDocument, reply: Option<ReplyTarget>) -> Option<Self> {
        let has_text = !document.text().trim().is_empty();
        has_text.then_some(Self { document, reply })
    }

    /// Reads a `TDLib` draft. Returns `None` if there is no draft or no text draft.
    ///
    /// Another device can save a reply without text.
    #[must_use]
    pub fn from_tdlib(draft: Option<&types::DraftMessage>) -> Option<Self> {
        let draft = draft?;
        let enums::InputMessageContent::InputMessageText(input) = &draft.input_message_text else {
            return None;
        };
        let reply = match &draft.reply_to {
            Some(enums::InputMessageReplyTo::Message(reply)) => Some(ReplyTarget {
                message_id: reply.message_id,
                quote: reply.quote.clone(),
            }),
            _ => None,
        };
        Some(Self {
            document: ComposerDocument::from_formatted_text(&input.text),
            reply,
        })
    }

    fn to_tdlib(&self) -> types::DraftMessage {
        let text = types::InputMessageText {
            text: self.document.to_formatted_text(),
            link_preview_options: None,
            clear_draft: false,
        };
        types::DraftMessage {
            reply_to: self.reply.clone().map(input_reply),
            // `TDLib` sets the date.
            date: 0,
            input_message_text: enums::InputMessageContent::InputMessageText(text),
            effect_id: 0,
            suggested_post_info: None,
        }
    }
}

impl Client {
    /// Replaces the draft of the chat. `None` removes it.
    ///
    /// `TDLib` reports the change with `updateChatDraftMessage`.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the draft.
    pub async fn set_draft(&self, chat_id: i64, draft: Option<&Draft>) -> Result<()> {
        let draft = draft.map(Draft::to_tdlib);
        functions::set_chat_draft_message(chat_id, None, draft, self.id())
            .await
            .map_err(Error::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::composer_document::{ComposerStyle, StyleRange};

    fn document(text: &str) -> ComposerDocument {
        let bold = StyleRange {
            range: 0..2,
            style: ComposerStyle::Bold,
        };
        ComposerDocument::new(text.to_owned(), vec![bold])
    }

    #[test]
    fn a_draft_survives_tdlib_with_its_format_and_reply() {
        let reply = ReplyTarget {
            message_id: 7,
            quote: None,
        };
        let draft = Draft::from_input(document("hello"), Some(reply)).unwrap();
        assert_eq!(Draft::from_tdlib(Some(&draft.to_tdlib())), Some(draft));
    }

    #[test]
    fn an_input_without_text_gives_no_draft() {
        assert_eq!(Draft::from_input(document(" \n"), None), None);
        assert_eq!(Draft::from_tdlib(None), None);
    }
}
