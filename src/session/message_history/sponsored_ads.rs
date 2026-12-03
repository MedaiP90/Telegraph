// SPDX-License-Identifier: GPL-3.0-or-later

//! The sponsored messages of one open history: their request, views, and place.
//!
//! Do not add code that hides, filters, or delays them (D-027).

use std::collections::HashSet;

use telegraph_core::{SponsoredMessages, sponsored_placements};

use crate::session::{Message, Sponsored};

/// A message and the sponsored message that must show below it, or `None` to remove it.
pub(super) type Placement = (Message, Option<Sponsored>);

/// Where the request for the sponsored messages is.
#[derive(Debug, Default)]
enum Request {
    #[default]
    NotSent,
    Pending,
    Failed,
    Done {
        messages: SponsoredMessages,
        /// The newest message at the time of the answer.
        anchor: i64,
    },
}

/// The sponsored messages that one open of a chat got. The next open asks again.
#[derive(Debug, Default)]
pub(super) struct SponsoredAds {
    request: Request,
    /// Changes at each clear. An answer for an earlier open is dropped.
    open_count: u32,
    /// Messages whose view `TDLib` already knows.
    viewed: HashSet<i64>,
    /// Messages that got a sponsored message at the last placement.
    holders: Vec<Message>,
}

impl SponsoredAds {
    /// Starts a request. Returns the number of this open, or `None` if the open already
    /// has a request.
    pub(super) fn begin_request(&mut self) -> Option<u32> {
        if !matches!(self.request, Request::NotSent) {
            return None;
        }
        self.request = Request::Pending;
        Some(self.open_count)
    }

    /// Keeps the answer of a request. `None` means that it failed. Returns `true` if
    /// there are messages to show.
    pub(super) fn finish_request(
        &mut self,
        open_count: u32,
        answer: Option<SponsoredMessages>,
        newest_id: i64,
    ) -> bool {
        if open_count != self.open_count {
            return false;
        }
        let has_messages = answer
            .as_ref()
            .is_some_and(|messages| !messages.messages.is_empty());
        self.request = answer.map_or(Request::Failed, |messages| Request::Done {
            messages,
            anchor: newest_id,
        });
        has_messages
    }

    /// Allows one more request after a failed one.
    pub(super) fn retry(&mut self) {
        if matches!(self.request, Request::Failed) {
            self.request = Request::NotSent;
        }
    }

    /// Forgets all, at the end of an open. The next placement removes what shows.
    pub(super) fn clear(&mut self) {
        *self = Self {
            open_count: self.open_count.wrapping_add(1),
            holders: std::mem::take(&mut self.holders),
            ..Self::default()
        };
    }

    /// Drops the messages after the server hid them for the user.
    pub(super) fn remove_hidden_by_server(&mut self) {
        if let Request::Done { messages, .. } = &mut self.request {
            messages.messages.clear();
        }
    }

    /// Returns `true` one time for each shown message: then `TDLib` must get its view.
    pub(super) fn mark_viewed(&mut self, message_id: i64) -> bool {
        self.contains(message_id) && self.viewed.insert(message_id)
    }

    /// Gives each sponsored message to a loaded message. `loaded` has all of them, the
    /// oldest first.
    ///
    /// Returns what to set on the messages. The caller sets it after it ends the borrow
    /// of this value, because the handlers of the messages run then.
    pub(super) fn place(&mut self, loaded: &[Message], has_newer: bool) -> Vec<Placement> {
        let placed = self.placed(loaded, has_newer);
        let holders = placed.iter().map(|(message, _)| message.clone()).collect();
        let removed: Vec<Placement> = std::mem::replace(&mut self.holders, holders)
            .into_iter()
            .filter(|old| !self.holders.contains(old))
            .map(|old| (old, None))
            .collect();
        removed
            .into_iter()
            .chain(placed.into_iter().map(|(message, ad)| (message, Some(ad))))
            .collect()
    }

    /// Returns `true` if a placement has nothing to set or to remove.
    pub(super) fn is_idle(&self) -> bool {
        let has_messages = matches!(&self.request, Request::Done { messages, .. }
            if !messages.messages.is_empty());
        !has_messages && self.holders.is_empty()
    }

    fn placed(&self, loaded: &[Message], has_newer: bool) -> Vec<(Message, Sponsored)> {
        let Request::Done { messages, anchor } = &self.request else {
            return Vec::new();
        };
        let ids: Vec<i64> = loaded.iter().map(Message::id).collect();
        sponsored_placements(
            &ids,
            has_newer,
            *anchor,
            messages.messages_between,
            messages.messages.len(),
        )
        .into_iter()
        .filter_map(|(id, index)| {
            let message = loaded.iter().find(|message| message.id() == id)?;
            let ad = Sponsored(messages.messages[index].clone());
            Some((message.clone(), ad))
        })
        .collect()
    }

    fn contains(&self, message_id: i64) -> bool {
        matches!(&self.request, Request::Done { messages, .. }
            if messages.messages.iter().any(|message| message.message_id == message_id))
    }
}

#[cfg(test)]
mod tests {
    use telegraph_core::{MessageData, SponsoredData};

    use super::*;

    fn answer() -> SponsoredMessages {
        SponsoredMessages {
            messages: vec![SponsoredData {
                message_id: 100,
                ..SponsoredData::default()
            }],
            messages_between: 0,
        }
    }

    fn loaded() -> SponsoredAds {
        let mut state = SponsoredAds::default();
        let open = state.begin_request().expect("a new state has no request");
        assert!(state.finish_request(open, Some(answer()), 2));
        state
    }

    #[test]
    fn a_message_that_comes_into_view_again_is_viewed_one_time() {
        let mut state = loaded();
        assert!(state.mark_viewed(100));
        assert!(!state.mark_viewed(100));
        assert!(!state.mark_viewed(1));
    }

    #[test]
    fn one_open_sends_one_request() {
        let mut state = loaded();
        assert_eq!(state.begin_request(), None);
        state.clear();
        assert!(state.begin_request().is_some());
    }

    #[test]
    fn an_answer_for_an_earlier_open_is_dropped() {
        let mut state = SponsoredAds::default();
        let open = state.begin_request().expect("a new state has no request");
        state.clear();
        assert!(!state.finish_request(open, Some(answer()), 2));
        let message = Message::new(MessageData::default(), None);
        assert_eq!(state.place(&[message], false), []);
    }

    #[test]
    fn a_failed_request_can_go_again() {
        let mut state = SponsoredAds::default();
        let open = state.begin_request().expect("a new state has no request");
        assert!(!state.finish_request(open, None, 2));
        assert_eq!(state.begin_request(), None);
        state.retry();
        assert!(state.begin_request().is_some());
    }
}
