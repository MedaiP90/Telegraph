// SPDX-License-Identifier: GPL-3.0-or-later

//! What a chat row shows about its chat.

use gettextrs::{gettext, ngettext};
use gtk::glib;
use gtk::prelude::*;
use telegraph_core::{ChatListId, MessagePreviewData, MessageSender, SendState, Summary};

use super::time::message_time;
use crate::session::{Chat, ChatType, SecretChat, Session, Supergroup, User, summary_text};

/// Larger counts show as "999+".
const MAX_SHOWN_COUNT: i32 = 999;

/// Warning and quality marks next to the title.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[expect(clippy::struct_excessive_bools, reason = "independent marks")]
pub struct Marks {
    pub verified: bool,
    pub premium: bool,
    pub scam: bool,
    pub fake: bool,
}

/// Text before the preview.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Prefix {
    Draft,
    /// Name of the sender in a group.
    Sender(String),
}

/// State of an outgoing last message.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Delivery {
    Pending,
    Failed,
    Sent,
    Read,
}

/// All the values of one row.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
#[expect(clippy::struct_excessive_bools, reason = "independent icons")]
pub(super) struct RowContent {
    pub(super) title: String,
    pub(super) marks: Marks,
    pub(super) muted: bool,
    pub(super) time: String,
    pub(super) delivery: Option<Delivery>,
    pub(super) prefix: Option<Prefix>,
    /// One line of text.
    pub(super) preview: String,
    /// What the members do now. Not empty: it shows in place of the preview.
    pub(super) action: String,
    pub(super) mention: bool,
    pub(super) reaction: bool,
    /// Text of the unread badge. Empty text: the user marked the chat as unread.
    pub(super) unread: Option<String>,
    pub(super) pinned: bool,
    unread_count: i32,
}

impl RowContent {
    /// Reads the row values from the chat. `list` is the list that shows the row.
    pub(super) fn of(
        chat: &Chat,
        session: &Session,
        list: ChatListId,
        now: &glib::DateTime,
    ) -> Self {
        let is_saved_messages =
            chat.chat_type() == ChatType::Private && chat.id() == session.my_id();
        let draft = chat.draft();
        let message = chat.last_message().map(|preview| preview.0);
        let unread_count = chat.unread_count();
        let unread = unread_badge(unread_count, chat.is_marked_as_unread());
        let is_pinned = chat
            .positions()
            .0
            .get(&list)
            .is_some_and(|place| place.is_pinned);
        Self {
            title: chat_title(chat, is_saved_messages),
            marks: if is_saved_messages {
                Marks::default()
            } else {
                chat_marks(chat, session)
            },
            muted: chat.is_muted(),
            time: message
                .as_ref()
                .map_or_else(String::new, |message| message_time(message.date, now)),
            delivery: message
                .as_ref()
                .filter(|_| !is_saved_messages)
                .and_then(|message| delivery(message, chat.last_read_outbox_id())),
            prefix: if draft.is_empty() {
                sender_name(chat, session, message.as_ref()).map(Prefix::Sender)
            } else {
                Some(Prefix::Draft)
            },
            preview: preview(&draft, message.as_ref()),
            action: chat.action_text(),
            mention: chat.unread_mention_count() > 0,
            reaction: chat.unread_reaction_count() > 0,
            pinned: is_pinned && unread.is_none(),
            unread,
            unread_count,
        }
    }

    /// Returns the text that a screen reader reads for the row.
    pub(super) fn accessible_label(&self) -> String {
        let preview = match &self.prefix {
            Some(prefix) => format!("{} {}", prefix.text(), self.preview),
            None => self.preview.clone(),
        };
        let has_message = !preview.is_empty();
        let template = match (u32::try_from(self.unread_count), has_message) {
            (Ok(count @ 1..), true) => ngettext(
                "{title}, {count} unread message, last message: {preview}, {time}",
                "{title}, {count} unread messages, last message: {preview}, {time}",
                count,
            ),
            (Ok(count @ 1..), false) => ngettext(
                "{title}, {count} unread message",
                "{title}, {count} unread messages",
                count,
            ),
            (_, true) => gettext("{title}, last message: {preview}, {time}"),
            (_, false) => "{title}".to_owned(),
        };
        // The preview goes last: its text can contain a placeholder.
        let label = template
            .replace("{count}", &self.unread_count.to_string())
            .replace("{time}", &self.time)
            .replace("{title}", &self.title)
            .replace("{preview}", &preview);
        if self.action.is_empty() {
            label
        } else {
            format!("{label}, {}", self.action)
        }
    }
}

impl Prefix {
    pub(super) fn text(&self) -> String {
        match self {
            Self::Draft => gettext("Draft:"),
            // Translators: shown before a message in a group. {name} is the sender.
            Self::Sender(name) => gettext("{name}:").replace("{name}", name),
        }
    }
}

/// Returns the name to show for the chat.
pub fn chat_title(chat: &Chat, is_saved_messages: bool) -> String {
    if is_saved_messages {
        return gettext("Saved Messages");
    }
    let title = chat.title();
    if title.is_empty() {
        gettext("Deleted Account")
    } else {
        title
    }
}

/// Returns the user of a private or secret chat.
pub fn peer_user(chat: &Chat, session: &Session) -> Option<User> {
    let related = chat.related_object();
    related.downcast_ref::<User>().cloned().or_else(|| {
        let secret = related.downcast_ref::<SecretChat>()?;
        session.user(secret.user_id())
    })
}

/// An object outside the chat that changes the row, and its properties to watch.
pub(super) type Source = (glib::Object, &'static [&'static str]);

/// Returns the owner of the marks and the sender of the last message.
///
/// The sender changes with the last message.
pub(super) fn sources(chat: &Chat, session: &Session) -> Vec<Source> {
    let marks_owner = peer_user(chat, session).map_or_else(|| chat.related_object(), Cast::upcast);
    let marks: Source = (
        marks_owner,
        &["is-verified", "is-premium", "is-scam", "is-fake"],
    );
    let message = chat.last_message().map(|preview| preview.0);
    let sender = shown_sender(chat, message.as_ref()).and_then(|sender| match sender {
        MessageSender::User(id) => session
            .user(id)
            .map(|user| -> Source { (user.upcast(), &["first-name", "user-type"]) }),
        MessageSender::Chat(id) => session
            .chat(id)
            .map(|sender| -> Source { (sender.upcast(), &["title"]) }),
    });
    std::iter::once(marks).chain(sender).collect()
}

/// Returns the marks of the user or group of the chat.
pub fn chat_marks(chat: &Chat, session: &Session) -> Marks {
    if let Some(user) = peer_user(chat, session) {
        Marks {
            verified: user.is_verified(),
            premium: user.is_premium(),
            scam: user.is_scam(),
            fake: user.is_fake(),
        }
    } else if let Some(group) = chat.related_object().downcast_ref::<Supergroup>() {
        Marks {
            verified: group.is_verified(),
            premium: false,
            scam: group.is_scam(),
            fake: group.is_fake(),
        }
    } else {
        Marks::default()
    }
}

/// Returns the sender that the row names: only in a group, and not for events.
fn shown_sender(chat: &Chat, message: Option<&MessagePreviewData>) -> Option<MessageSender> {
    let message = message?;
    let is_group = matches!(
        chat.chat_type(),
        ChatType::BasicGroup | ChatType::Supergroup
    );
    let is_event = matches!(message.content, Summary::Service(_));
    // An anonymous administrator sends as the group itself: no name.
    let is_the_group = message.sender == MessageSender::Chat(chat.id());
    (is_group && !is_event && !is_the_group).then_some(message.sender)
}

/// Returns the name before the last message of a group.
fn sender_name(
    chat: &Chat,
    session: &Session,
    message: Option<&MessagePreviewData>,
) -> Option<String> {
    let sender = shown_sender(chat, message)?;
    if message?.is_outgoing {
        return Some(gettext("You"));
    }
    match sender {
        MessageSender::User(id) => session.user(id).map(|user| user.short_name()),
        MessageSender::Chat(id) => session.chat(id).map(|sender| sender.title()),
    }
}

/// Returns the draft or the last message as one line.
fn preview(draft: &str, message: Option<&MessagePreviewData>) -> String {
    let text = match message {
        _ if !draft.is_empty() => draft.to_owned(),
        Some(message) => summary_text(&message.content, message.is_outgoing),
        None => String::new(),
    };
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn delivery(message: &MessagePreviewData, last_read_outbox_id: i64) -> Option<Delivery> {
    message.is_outgoing.then_some(match message.send_state {
        SendState::Pending => Delivery::Pending,
        SendState::Failed => Delivery::Failed,
        SendState::Sent if message.id <= last_read_outbox_id => Delivery::Read,
        SendState::Sent => Delivery::Sent,
    })
}

/// Returns the text of an unread badge. `None`: there is no badge.
pub fn unread_badge(count: i32, is_marked_as_unread: bool) -> Option<String> {
    if count > MAX_SHOWN_COUNT {
        Some(format!("{MAX_SHOWN_COUNT}+"))
    } else if count > 0 {
        Some(count.to_string())
    } else {
        is_marked_as_unread.then(String::new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outgoing(id: i64, send_state: SendState) -> MessagePreviewData {
        MessagePreviewData {
            id,
            is_outgoing: true,
            send_state,
            ..MessagePreviewData::default()
        }
    }

    fn row(unread_count: i32, preview: &str) -> RowContent {
        RowContent {
            title: "Ada".to_owned(),
            time: "10:00".to_owned(),
            preview: preview.to_owned(),
            unread_count,
            ..RowContent::default()
        }
    }

    #[test]
    fn unread_badge_caps_the_count() {
        assert_eq!(unread_badge(0, false), None);
        assert_eq!(unread_badge(0, true), Some(String::new()));
        assert_eq!(unread_badge(999, false), Some("999".to_owned()));
        assert_eq!(unread_badge(1000, false), Some("999+".to_owned()));
    }

    #[test]
    fn delivery_compares_with_the_read_position() {
        assert_eq!(
            delivery(&outgoing(5, SendState::Sent), 5),
            Some(Delivery::Read)
        );
        assert_eq!(
            delivery(&outgoing(6, SendState::Sent), 5),
            Some(Delivery::Sent)
        );
        assert_eq!(
            delivery(&outgoing(5, SendState::Pending), 5),
            Some(Delivery::Pending)
        );
        assert_eq!(delivery(&MessagePreviewData::default(), 5), None);
    }

    #[test]
    fn preview_prefers_the_draft_and_has_one_line() {
        let message = MessagePreviewData {
            content: Summary::Text("old".to_owned()),
            ..MessagePreviewData::default()
        };
        assert_eq!(preview("new\n  draft", Some(&message)), "new draft");
        assert_eq!(preview("", Some(&message)), "old");
        assert_eq!(preview("", None), "");
    }

    #[test]
    fn accessible_label_has_only_the_known_parts() {
        assert_eq!(row(0, "").accessible_label(), "Ada");
        assert_eq!(row(1, "").accessible_label(), "Ada, 1 unread message");
        assert_eq!(
            row(2, "{title}").accessible_label(),
            "Ada, 2 unread messages, last message: {title}, 10:00"
        );
    }
}
