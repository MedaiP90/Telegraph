// SPDX-License-Identifier: GPL-3.0-or-later

//! The requests that write to a chat, the reply to a message, and the rhythm of the
//! typing status.

use std::time::{Duration, Instant};

use tdlib_rs::{enums, functions, types};

use crate::client::Client;
use crate::composer_document::ComposerDocument;
use crate::error::{Error, Result};
use crate::link_preview::PreviewSettings;

/// Telegram shows a typing status for about 6 seconds. Send it again before that.
const TYPING_INTERVAL: Duration = Duration::from_secs(5);

/// `TDLib` default of the option `message_reply_quote_length_max`, in characters.
const MAX_QUOTE_CHARS: usize = 1024;

/// The message that a new message answers.
#[derive(Clone, Debug, PartialEq)]
pub struct ReplyTarget {
    /// The answered message, in the same chat.
    pub message_id: i64,
    /// The part of its text that the user selected.
    pub quote: Option<types::InputTextQuote>,
}

/// Returns the quote of a selection in a message. `None` if the message does not have
/// the selected text.
///
/// `shown_before` is the shown text of the message before the selection. It tells which
/// occurrence of a repeated text the user selected.
#[must_use]
pub fn text_quote(
    message: &types::FormattedText,
    shown_before: &str,
    selected: &str,
) -> Option<types::InputTextQuote> {
    let selected: String = selected.chars().take(MAX_QUOTE_CHARS).collect();
    if selected.is_empty() {
        return None;
    }
    // ponytail: counts occurrences that do not overlap. A repeated pattern that overlaps
    // itself, such as "aa" in "aaaa", can give the position of a neighbor.
    let earlier = shown_before.matches(&selected).count();
    let (start, _) = message
        .text
        .match_indices(&selected)
        .nth(earlier)
        .or_else(|| message.text.match_indices(&selected).next())?;
    let position = utf16_length(&message.text[..start]);
    let entities = quote_entities(&message.entities, position, utf16_length(&selected));
    Some(types::InputTextQuote {
        text: types::FormattedText {
            text: selected,
            entities,
        },
        position,
    })
}

fn utf16_length(text: &str) -> i32 {
    i32::try_from(text.encode_utf16().count()).unwrap_or(i32::MAX)
}

/// Cuts the entities to the quote. `TDLib` needs the formats of these types in a quote.
fn quote_entities(
    entities: &[types::TextEntity],
    start: i32,
    length: i32,
) -> Vec<types::TextEntity> {
    use enums::TextEntityType as Kind;
    let end = start.saturating_add(length);
    entities
        .iter()
        .filter(|entity| {
            matches!(
                entity.r#type,
                Kind::Bold
                    | Kind::Italic
                    | Kind::Underline
                    | Kind::Strikethrough
                    | Kind::Spoiler
                    | Kind::CustomEmoji(_)
            )
        })
        .filter_map(|entity| {
            let from = entity.offset.max(start);
            let to = entity.offset.saturating_add(entity.length).min(end);
            (from < to).then(|| types::TextEntity {
                offset: from - start,
                length: to - from,
                r#type: entity.r#type.clone(),
            })
        })
        .collect()
}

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
    /// Sends a text message, as a reply if `reply` is set, and removes the draft of the
    /// chat.
    ///
    /// `TDLib` reports the message with `updateNewMessage`.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the message.
    pub async fn send_text(
        &self,
        chat_id: i64,
        document: &ComposerDocument,
        reply: Option<ReplyTarget>,
        preview: &PreviewSettings,
    ) -> Result<()> {
        let text = self.outgoing_text(document).await?;
        let mut preview = preview.clone();
        // The input can change after the user made a choice.
        if preview != PreviewSettings::default() {
            preview.keep_for(&self.input_urls(document).await?);
        }
        let content = text_content(text, preview.to_options(), true);
        let reply_to = reply.map(input_reply);
        functions::send_message(chat_id, None, reply_to, None, content, self.id()).await?;
        Ok(())
    }

    /// Sends the comment of a forward. The draft of the chat stays.
    pub(crate) async fn send_comment(&self, chat_id: i64, comment: &str) -> Result<()> {
        let document = ComposerDocument::new(comment.to_owned(), Vec::new());
        let content = text_content(self.outgoing_text(&document).await?, None, false);
        functions::send_message(chat_id, None, None, None, content, self.id()).await?;
        Ok(())
    }

    /// Replaces the text of a message. The link preview settings and the draft stay.
    ///
    /// `TDLib` reports the change with `updateMessageContent` and `updateMessageEdited`.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the new text.
    pub async fn edit_text(
        &self,
        chat_id: i64,
        message_id: i64,
        document: &ComposerDocument,
    ) -> Result<()> {
        let enums::Message::Message(message) =
            functions::get_message(chat_id, message_id, self.id()).await?;
        let options = match message.content {
            enums::MessageContent::MessageText(old) => old.link_preview_options,
            _ => None,
        };
        let text = self.outgoing_text(document).await?;
        let content = text_content(text, options, false);
        functions::edit_message_text(chat_id, message_id, content, self.id()).await?;
        Ok(())
    }

    /// `TDLib` reads the Markdown markers of a document that has no formats. A document
    /// with formats goes as it is.
    pub(crate) async fn outgoing_text(
        &self,
        document: &ComposerDocument,
    ) -> Result<types::FormattedText> {
        let text = document.to_formatted_text();
        if !text.entities.is_empty() {
            return Ok(text);
        }
        let enums::FormattedText::FormattedText(parsed) =
            functions::parse_markdown(text, self.id()).await?;
        Ok(parsed)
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

pub(crate) fn input_reply(reply: ReplyTarget) -> enums::InputMessageReplyTo {
    enums::InputMessageReplyTo::Message(types::InputMessageReplyToMessage {
        message_id: reply.message_id,
        quote: reply.quote,
        checklist_task_id: 0,
    })
}

fn text_content(
    text: types::FormattedText,
    link_preview_options: Option<types::LinkPreviewOptions>,
    clear_draft: bool,
) -> enums::InputMessageContent {
    enums::InputMessageContent::InputMessageText(types::InputMessageText {
        text,
        link_preview_options,
        clear_draft,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seconds(count: u64) -> Duration {
        Duration::from_secs(count)
    }

    fn formatted(text: &str, entities: Vec<types::TextEntity>) -> types::FormattedText {
        types::FormattedText {
            text: text.to_owned(),
            entities,
        }
    }

    fn entity(offset: i32, length: i32, r#type: enums::TextEntityType) -> types::TextEntity {
        types::TextEntity {
            offset,
            length,
            r#type,
        }
    }

    #[test]
    fn a_quote_position_counts_utf16_units() {
        // Each emoji has two units.
        let quote = text_quote(
            &formatted("😀 hi 👍 there", Vec::new()),
            "😀 hi ",
            "👍 there",
        );
        let quote = quote.unwrap();
        assert_eq!((quote.position, quote.text.text.as_str()), (6, "👍 there"));
    }

    #[test]
    fn a_quote_of_a_repeated_text_takes_the_selected_occurrence() {
        let message = formatted("go 🚀 go", Vec::new());
        assert_eq!(text_quote(&message, "", "go").unwrap().position, 0);
        assert_eq!(text_quote(&message, "go 🚀 ", "go").unwrap().position, 6);
    }

    #[test]
    fn a_quote_keeps_the_allowed_formats_inside_it() {
        let message = formatted(
            "one two three",
            vec![
                entity(0, 7, enums::TextEntityType::Bold),
                entity(4, 3, enums::TextEntityType::Code),
                entity(8, 5, enums::TextEntityType::Italic),
            ],
        );
        let quote = text_quote(&message, "one ", "two").unwrap();
        assert_eq!(
            quote.text.entities,
            vec![entity(0, 3, enums::TextEntityType::Bold)]
        );
    }

    #[test]
    fn a_text_that_the_message_does_not_have_gives_no_quote() {
        let message = formatted("hello", Vec::new());
        assert_eq!(text_quote(&message, "", "bye"), None);
        assert_eq!(text_quote(&message, "", ""), None);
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
