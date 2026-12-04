// SPDX-License-Identifier: GPL-3.0-or-later

//! The reply mode of the composer: start it, and choose its message with the keyboard.

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::glib;
use telegraph_core::tdlib::types::InputTextQuote;
use telegraph_core::{
    CanSend, MessageContentData, MessageData, ReplyTarget, is_selectable, text_quote, visible_text,
};

use super::imp::{REPLY_PICKED_SIGNAL, TelegraphComposer};
use crate::session::{ChatType, Message, summary_text};
use crate::ui::message_row::sender_name;

/// The text that the user selected in a message.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Selection {
    /// The shown text of the message before the selection.
    pub before: String,
    pub selected: String,
}

/// The direction of a move through the messages that the user can answer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ReplyStep {
    Older,
    Newer,
}

impl TelegraphComposer {
    /// Starts a reply. Asks first if it drops changes of an edit.
    pub(super) fn reply(&self, message: &Message, selection: Option<Selection>) {
        let composer = self.obj().clone();
        let message = message.clone();
        glib::spawn_future_local(async move {
            let imp = composer.imp();
            let chat_id = message.chat_id();
            let is_free = !imp.is_editing() || imp.leave_edit().await;
            if is_free && imp.shows_chat(chat_id) {
                imp.start_reply(&message, selection);
                imp.focus_input();
            }
        });
    }

    fn start_reply(&self, message: &Message, selection: Option<Selection>) {
        let Some((_, chat)) = self.bound() else {
            return;
        };
        if chat.can_send() != CanSend::Yes {
            return;
        }
        let data = message.data();
        // Secret chats do not accept quotes.
        let quote = match (&data.content, selection) {
            (MessageContentData::Text(text, _), Some(selection))
                if chat.chat_type() != ChatType::Secret =>
            {
                text_quote(text, &selection.before, &selection.selected)
            }
            _ => None,
        };
        let header = reply_header(&data, message.sender(), quote.as_ref());
        self.reply_header.replace(header);
        self.mode.borrow_mut().start_reply(ReplyTarget {
            message_id: data.id,
            quote,
        });
        self.refresh_mode();
        self.schedule_draft_save();
    }

    /// Answers the loaded message before or after the one of the current reply.
    pub(super) fn step_reply(&self, step: ReplyStep) {
        if self.is_editing() {
            return;
        }
        let Some((session, chat)) = self.bound() else {
            return;
        };
        if chat.can_send() != CanSend::Yes {
            return;
        }
        let Some(history) = session.message_history(chat.id()) else {
            return;
        };
        let messages: Vec<Message> = (0..history.n_items())
            .filter_map(|position| history.item(position).and_downcast::<Message>())
            .filter(|message| is_selectable(&message.data()))
            .collect();
        let ids: Vec<i64> = messages.iter().map(Message::id).collect();
        let current = self.mode.borrow().replying_to();
        match next_target(&ids, current, step) {
            Some(id) => {
                if let Some(message) = messages.iter().find(|message| message.id() == id) {
                    self.start_reply(message, None);
                    self.obj().emit_by_name::<()>(REPLY_PICKED_SIGNAL, &[&id]);
                }
            }
            // A step past the newest message ends the reply.
            None => self.cancel(),
        }
    }
}

/// Returns the title and the text of the context bar of a reply.
pub(super) fn reply_header(
    data: &MessageData,
    sender: Option<glib::Object>,
    quote: Option<&InputTextQuote>,
) -> (String, String) {
    let name = sender.map_or_else(String::new, |sender| sender_name(&sender));
    let preview = quote.map_or_else(
        || summary_text(&data.content.summary(), data.is_outgoing),
        |quote| visible_text(&quote.text).replace('\n', " "),
    );
    let title = gettext("Reply to {name}").replace("{name}", &name);
    (title, preview)
}

/// Returns the message to answer after a step. `ids` go from the oldest to the newest.
/// `None` means no reply.
fn next_target(ids: &[i64], current: Option<i64>, step: ReplyStep) -> Option<i64> {
    let index = current.and_then(|current| ids.iter().position(|&id| id == current));
    let next = match (index, step) {
        (Some(index), ReplyStep::Older) => Some(index.saturating_sub(1)),
        (Some(index), ReplyStep::Newer) => Some(index + 1),
        (None, ReplyStep::Older) => ids.len().checked_sub(1),
        (None, ReplyStep::Newer) => None,
    };
    next.and_then(|next| ids.get(next).copied())
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDS: [i64; 3] = [1, 2, 3];

    #[test]
    fn the_first_step_up_takes_the_newest_message() {
        assert_eq!(next_target(&IDS, None, ReplyStep::Older), Some(3));
        assert_eq!(next_target(&IDS, None, ReplyStep::Newer), None);
        assert_eq!(next_target(&[], None, ReplyStep::Older), None);
    }

    #[test]
    fn the_steps_stop_at_the_oldest_and_leave_after_the_newest() {
        assert_eq!(next_target(&IDS, Some(2), ReplyStep::Older), Some(1));
        assert_eq!(next_target(&IDS, Some(1), ReplyStep::Older), Some(1));
        assert_eq!(next_target(&IDS, Some(2), ReplyStep::Newer), Some(3));
        assert_eq!(next_target(&IDS, Some(3), ReplyStep::Newer), None);
    }
}
