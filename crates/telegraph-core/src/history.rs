// SPDX-License-Identifier: GPL-3.0-or-later

//! The requests for the history of a chat and the ranges of its pages.

use tdlib_rs::{enums, functions};

use crate::client::Client;
use crate::error::{Error, Result};
use crate::model::chat::ChatKind;
use crate::model::message::MessageData;

/// Messages of one page.
pub const HISTORY_PAGE_LIMIT: usize = 50;

/// [`HISTORY_PAGE_LIMIT`] in the type of `TDLib`.
const REQUEST_LIMIT: i32 = 50;

/// `TDLib` error code of a message that does not exist.
const NOT_FOUND_CODE: i32 = 404;

/// Newer messages that a page around a message asks for.
const AROUND_NEWER_COUNT: i32 = 25;

/// The part of a history to load.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryPage {
    /// Messages before the oldest loaded one. The last page if none is loaded.
    Older,
    /// Messages after the newest loaded one.
    Newer,
    /// Messages on both sides of the message with this identifier.
    Around(i64),
}

/// Arguments of `getChatHistory` that select a range.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistoryRange {
    /// Message where the range starts. 0 is the last message of the chat.
    pub from_message_id: i64,
    /// 0, or the negative number of newer messages to add.
    pub offset: i32,
}

impl HistoryPage {
    /// Returns the range to request. `oldest` and `newest` are 0 if nothing is loaded.
    #[must_use]
    pub fn range(self, oldest: i64, newest: i64) -> HistoryRange {
        let (from_message_id, offset) = match self {
            Self::Older => (oldest, 0),
            // One less than the limit, so that the page also has `newest`.
            Self::Newer => (newest, 1 - REQUEST_LIMIT),
            Self::Around(id) => (id, -AROUND_NEWER_COUNT),
        };
        HistoryRange {
            from_message_id,
            offset,
        }
    }
}

impl Client {
    /// Returns messages of a chat, the newest first.
    ///
    /// `TDLib` can return fewer messages than the page limit also when the chat has more.
    /// Ask again until a request adds no message.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn chat_history(
        &self,
        chat_id: i64,
        range: HistoryRange,
    ) -> Result<Vec<MessageData>> {
        let enums::Messages::Messages(page) = functions::get_chat_history(
            chat_id,
            range.from_message_id,
            range.offset,
            REQUEST_LIMIT,
            false,
            self.id(),
        )
        .await?;
        Ok(page
            .messages
            .into_iter()
            .flatten()
            .map(MessageData::from)
            .collect())
    }

    /// Returns one message of the chat.
    ///
    /// # Errors
    ///
    /// Returns an error if the message does not exist or the request fails.
    pub async fn message(&self, chat_id: i64, message_id: i64) -> Result<MessageData> {
        let enums::Message::Message(message) =
            functions::get_message(chat_id, message_id, self.id()).await?;
        Ok(message.into())
    }

    /// Returns the message that the message answers. `None` if it is deleted or the
    /// account cannot see it.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails for a different reason.
    pub async fn replied_message(
        &self,
        chat_id: i64,
        message_id: i64,
    ) -> Result<Option<MessageData>> {
        match functions::get_replied_message(chat_id, message_id, self.id()).await {
            Ok(enums::Message::Message(message)) => Ok(Some(message.into())),
            Err(error) if error.code == NOT_FOUND_CODE => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// Tells `TDLib` that the user looks at the chat. Some chats send updates only then.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn open_chat(&self, chat_id: i64) -> Result<()> {
        functions::open_chat(chat_id, self.id())
            .await
            .map_err(Error::from)
    }

    /// Tells `TDLib` that the user saw the messages in the history of the chat. `TDLib`
    /// also reads their mentions and reactions. The chat must be open.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn view_messages(&self, chat_id: i64, message_ids: Vec<i64>) -> Result<()> {
        let source = Some(enums::MessageSource::ChatHistory);
        functions::view_messages(chat_id, message_ids, source, false, self.id())
            .await
            .map_err(Error::from)
    }

    /// Makes `TDLib` load the full information of a group or channel. The answer comes
    /// as updates, so it is not returned. A private chat needs nothing.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn load_full_info(&self, kind: ChatKind) -> Result<()> {
        match kind {
            ChatKind::BasicGroup { basic_group_id } => {
                functions::get_basic_group_full_info(basic_group_id, self.id()).await?;
            }
            ChatKind::Supergroup { supergroup_id, .. } => {
                functions::get_supergroup_full_info(supergroup_id, self.id()).await?;
            }
            ChatKind::Private { .. } | ChatKind::Secret { .. } => {}
        }
        Ok(())
    }

    /// Tells `TDLib` that the user does not look at the chat now.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn close_chat(&self, chat_id: i64) -> Result<()> {
        functions::close_chat(chat_id, self.id())
            .await
            .map_err(Error::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_page_has_its_range() {
        let range = |page: HistoryPage| {
            let range = page.range(10, 20);
            (range.from_message_id, range.offset)
        };
        assert_eq!(range(HistoryPage::Older), (10, 0));
        assert_eq!(range(HistoryPage::Newer), (20, -49));
        assert_eq!(range(HistoryPage::Around(15)), (15, -25));
        assert_eq!(usize::try_from(REQUEST_LIMIT), Ok(HISTORY_PAGE_LIMIT));
    }
}
