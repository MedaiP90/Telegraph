// SPDX-License-Identifier: GPL-3.0-or-later

//! The requests that write to a chat, and the rhythm of the typing status.

use std::time::{Duration, Instant};

use tdlib_rs::{enums, functions, types};

use crate::client::Client;
use crate::composer_document::ComposerDocument;
use crate::error::{Error, Result};

/// Telegram shows a typing status for about 6 seconds. Send it again before that.
const TYPING_INTERVAL: Duration = Duration::from_secs(5);

/// What the account tells the other members about its input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TypingSignal {
    /// The user writes.
    Typing,
    /// The user stopped.
    Cancel,
}

/// Decides when to send the typing status of one chat.
#[derive(Debug, Default)]
pub struct TypingThrottle {
    /// Time of the last `Typing` signal. `None` if the other side shows no status.
    sent_at: Option<Instant>,
}

impl TypingThrottle {
    /// Returns the signal to send after the input changed. `has_text` is `false` also
    /// when the chat closes.
    pub fn input_changed(&mut self, has_text: bool, now: Instant) -> Option<TypingSignal> {
        if !has_text {
            return self.sent_at.take().map(|_| TypingSignal::Cancel);
        }
        let is_recent = self
            .sent_at
            .is_some_and(|sent_at| now.duration_since(sent_at) < TYPING_INTERVAL);
        if is_recent {
            return None;
        }
        self.sent_at = Some(now);
        Some(TypingSignal::Typing)
    }
}

impl Client {
    /// Sends a text message and removes the draft of the chat.
    ///
    /// `TDLib` reads the Markdown markers of a document that has no formats. A document
    /// with formats goes as it is.
    ///
    /// `TDLib` reports the message with `updateNewMessage`.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the message.
    pub async fn send_text(&self, chat_id: i64, document: &ComposerDocument) -> Result<()> {
        let mut text = document.to_formatted_text();
        if text.entities.is_empty() {
            let enums::FormattedText::FormattedText(parsed) =
                functions::parse_markdown(text, self.id()).await?;
            text = parsed;
        }
        let content = text_content(text);
        functions::send_message(chat_id, None, None, None, content, self.id()).await?;
        Ok(())
    }

    /// Shows or removes the typing status of the account in the chat.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn send_typing(&self, chat_id: i64, signal: TypingSignal) -> Result<()> {
        let action = match signal {
            TypingSignal::Typing => enums::ChatAction::Typing,
            TypingSignal::Cancel => enums::ChatAction::Cancel,
        };
        functions::send_chat_action(chat_id, None, Some(action), self.id())
            .await
            .map_err(Error::from)
    }

    /// Makes the account a member of a public group or channel.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn join_chat(&self, chat_id: i64) -> Result<()> {
        functions::join_chat(chat_id, self.id())
            .await
            .map_err(Error::from)
    }
}

fn text_content(text: types::FormattedText) -> enums::InputMessageContent {
    enums::InputMessageContent::InputMessageText(types::InputMessageText {
        text,
        link_preview_options: None,
        clear_draft: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seconds(count: u64) -> Duration {
        Duration::from_secs(count)
    }

    #[test]
    fn typing_goes_at_most_every_five_seconds() {
        let start = Instant::now();
        let mut throttle = TypingThrottle::default();
        let mut at = |second| throttle.input_changed(true, start + seconds(second));
        assert_eq!(at(0), Some(TypingSignal::Typing));
        assert_eq!(at(4), None);
        assert_eq!(at(5), Some(TypingSignal::Typing));
        assert_eq!(at(9), None);
    }

    #[test]
    fn an_empty_input_cancels_one_time() {
        let now = Instant::now();
        let mut throttle = TypingThrottle::default();
        assert_eq!(throttle.input_changed(false, now), None);
        throttle.input_changed(true, now);
        assert_eq!(
            throttle.input_changed(false, now),
            Some(TypingSignal::Cancel)
        );
        assert_eq!(throttle.input_changed(false, now), None);
        // New text after a cancel does not wait.
        assert_eq!(
            throttle.input_changed(true, now),
            Some(TypingSignal::Typing)
        );
    }
}
