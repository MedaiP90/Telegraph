// SPDX-License-Identifier: GPL-3.0-or-later

//! The requests for chat lists and the state of their paging.

use tdlib_rs::functions;

use crate::client::Client;
use crate::error::{Error, Result};
use crate::model::chat_list::ChatListId;

/// Chats of the first page of a list.
const FIRST_PAGE_LIMIT: i32 = 30;

/// Chats of each next page.
const NEXT_PAGE_LIMIT: i32 = 50;

impl Client {
    /// Asks `TDLib` to load more chats of the list. The chats arrive as updates.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request. The code is 404 when the list
    /// has no more chats.
    pub async fn load_chats(&self, list: ChatListId, limit: i32) -> Result<()> {
        functions::load_chats(Some(list.into()), limit, self.id())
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
}

/// How the request for one page ended.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PageOutcome {
    /// `TDLib` loaded chats. The list can have more.
    Loaded,
    /// The list has no more chats.
    NoMore,
    /// The request failed. The same page can load again.
    Failed,
}

impl From<&Result<()>> for PageOutcome {
    fn from(result: &Result<()>) -> Self {
        match result {
            Ok(()) => Self::Loaded,
            Err(Error::Tdlib { code: 404, .. }) => Self::NoMore,
            Err(_) => Self::Failed,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Phase {
    #[default]
    Idle,
    Loading,
    Done,
}

/// The paging of one chat list. It permits one request at a time.
#[derive(Clone, Copy, Debug, Default)]
pub struct ChatListPaging {
    phase: Phase,
    has_loaded_page: bool,
}

impl ChatListPaging {
    /// Starts a page and returns its size. `None` while a page loads or when all
    /// chats are loaded.
    pub fn start(&mut self) -> Option<i32> {
        if self.phase != Phase::Idle {
            return None;
        }
        self.phase = Phase::Loading;
        Some(if self.has_loaded_page {
            NEXT_PAGE_LIMIT
        } else {
            FIRST_PAGE_LIMIT
        })
    }

    /// Ends the page that [`Self::start`] started.
    pub fn finish(&mut self, outcome: PageOutcome) {
        self.has_loaded_page |= outcome == PageOutcome::Loaded;
        self.phase = match outcome {
            PageOutcome::NoMore => Phase::Done,
            PageOutcome::Loaded | PageOutcome::Failed => Phase::Idle,
        };
    }

    /// Tells if all chats of the list are loaded.
    #[must_use]
    pub fn is_fully_loaded(self) -> bool {
        self.phase == Phase::Done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_page_loads_at_a_time() {
        let mut paging = ChatListPaging::default();
        assert_eq!(paging.start(), Some(FIRST_PAGE_LIMIT));
        assert_eq!(paging.start(), None);
    }

    #[test]
    fn next_pages_are_larger() {
        let mut paging = ChatListPaging::default();
        paging.start();
        paging.finish(PageOutcome::Loaded);
        assert_eq!(paging.start(), Some(NEXT_PAGE_LIMIT));
    }

    #[test]
    fn failed_first_page_loads_again() {
        let mut paging = ChatListPaging::default();
        paging.start();
        paging.finish(PageOutcome::Failed);
        assert_eq!(paging.start(), Some(FIRST_PAGE_LIMIT));
    }

    #[test]
    fn no_page_starts_after_the_last_one() {
        let mut paging = ChatListPaging::default();
        paging.start();
        paging.finish(PageOutcome::NoMore);
        assert!(paging.is_fully_loaded());
        assert_eq!(paging.start(), None);
    }

    #[test]
    fn code_404_means_no_more_chats() {
        let error = |code| {
            Err(Error::Tdlib {
                code,
                message: String::new(),
            })
        };
        assert_eq!(PageOutcome::from(&Ok(())), PageOutcome::Loaded);
        assert_eq!(PageOutcome::from(&error(404)), PageOutcome::NoMore);
        assert_eq!(PageOutcome::from(&error(400)), PageOutcome::Failed);
    }
}
