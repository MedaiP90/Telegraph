// SPDX-License-Identifier: GPL-3.0-or-later

//! What a message row shows about its message.

use gettextrs::gettext;
use gtk::glib;
use gtk::prelude::*;
use telegraph_core::{
    Block, MessageContentData, MessageData, MessageSender, SendState, Span, Summary, plain_text,
    to_blocks,
};

use super::headers::{forward_header, reply_content};
use crate::session::{
    Actor, Chat, ChatType, Message, MessageGroupPosition, Session, User, service_text, summary_text,
};
use crate::ui::chat_row::{chat_title, clock_time};
use crate::ui::delivery::Delivery;
use crate::ui::link_preview_card::PreviewContent;
use crate::ui::message_bubble::{BubbleContent, ForwardHeader};
use crate::ui::reply_preview::ReplyContent;

/// Returns the `User` or `Chat` of a sender, if `TDLib` sent it.
pub(super) type PeerLookup<'a> = dyn Fn(MessageSender) -> Option<glib::Object> + 'a;

/// The style classes of the libadwaita colors, by Telegram accent color ID.
///
/// `TDLib` has seven fixed colors: red, orange, violet, green, cyan, blue, and pink.
const ACCENT_CLASSES: [&str; 7] = [
    "accent-red",
    "accent-orange",
    "accent-purple",
    "accent-green",
    "accent-teal",
    "accent-blue",
    "accent-pink",
];

/// The avatar column of an incoming message in a group.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum AvatarSlot {
    /// No column: not a group, or an outgoing message.
    None,
    /// Empty column: a later message of the group has the avatar.
    Space,
    /// The last message of a group shows the avatar.
    Avatar,
}

/// What the type of the chat decides about its rows.
#[derive(Clone, Copy, Debug)]
struct ChatFacts {
    is_channel: bool,
    is_group: bool,
    is_saved_messages: bool,
}

impl ChatFacts {
    fn of(chat: &Chat, my_id: i64) -> Self {
        let chat_type = chat.chat_type();
        Self {
            is_channel: chat_type == ChatType::Channel,
            is_group: matches!(chat_type, ChatType::BasicGroup | ChatType::Supergroup),
            is_saved_messages: chat_type == ChatType::Private && chat.id() == my_id,
        }
    }
}

/// All the values of one row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct RowContent {
    pub(super) bubble: BubbleContent,
    pub(super) avatar: AvatarSlot,
    /// Who the screen reader names.
    author: String,
}

impl RowContent {
    /// Reads the row values. `my_id` is the user ID of the account.
    pub(super) fn of(chat: &Chat, message: &Message, my_id: i64, peer: &PeerLookup) -> Self {
        let data = message.data();
        let sender = message.sender();
        let group = message.group_position();
        let facts = ChatFacts::of(chat, my_id);
        // All posts of a channel are on the start side.
        let is_outgoing = data.is_outgoing && !facts.is_channel;
        // Only the incoming messages of a group show who sent them.
        let has_names = facts.is_group && !is_outgoing;
        let named_sender = sender
            .as_ref()
            .filter(|_| has_names && group.starts_group());
        let bubble = BubbleContent {
            sender: named_sender
                .map(|sender| (sender_name(sender), accent_class(accent_color_id(sender)))),
            is_outgoing,
            group,
            spoilers_revealed: message.spoilers_revealed(),
            expanded_quotes: message.expanded_quotes(),
            forward: forward_header(&data, peer),
            reply: reply_content(&data, message.replied().as_ref(), peer),
            ..message_values(&data, chat, facts)
        };
        Self {
            bubble,
            avatar: avatar_slot(has_names, group),
            author: author(chat, sender.as_ref(), facts, is_outgoing),
        }
    }

    /// Returns the text that a screen reader reads for the message.
    pub(super) fn accessible_label(&self) -> String {
        let bubble = &self.bubble;
        let hidden = (!bubble.spoilers_revealed).then(|| gettext("spoiler"));
        let forward = bubble.forward.as_ref().map(ForwardHeader::description);
        let reply = bubble.reply.as_ref().map(ReplyContent::description);
        let body = plain_text(&bubble.blocks, hidden.as_deref());
        let preview = bubble.preview.as_ref().map(PreviewContent::description);
        let text = forward
            .into_iter()
            .chain(reply)
            .chain([body])
            .chain(preview)
            .collect::<Vec<_>>()
            .join(", ");
        // The text goes last: it can contain a placeholder.
        let mut label = gettext("{sender}, {time}: {text}")
            .replace("{sender}", &self.author)
            .replace("{time}", &bubble.time)
            .replace("{text}", &text);
        let edited = bubble.edited.then(|| gettext("edited"));
        let state = bubble.delivery.map(Delivery::description);
        for part in edited.into_iter().chain(state) {
            label.push_str(", ");
            label.push_str(&part);
        }
        label
    }
}

/// Returns the sentence of a service message. `None` for a message with a bubble.
pub(super) fn service_line(session: &Session, chat: &Chat, message: &Message) -> Option<String> {
    let data = message.data();
    let MessageContentData::Unsupported(Summary::Service(kind)) = &data.content else {
        return None;
    };
    // ponytail: the row does not follow a name change of a user that the sentence names.
    let name_of = |sender| {
        session
            .peer(sender)
            .map_or_else(String::new, |peer| sender_name(&peer))
    };
    let actor = Actor {
        sender: data.sender,
        // A channel does things in its own name, also for its administrators.
        is_own: data.is_outgoing && !ChatFacts::of(chat, session.my_id()).is_channel,
        name_of: &name_of,
    };
    Some(service_text(kind, &actor))
}

/// Returns the bubble values that come from the message itself. The sender, the side,
/// and the group place keep their defaults.
fn message_values(data: &MessageData, chat: &Chat, facts: ChatFacts) -> BubbleContent {
    // A channel and Saved Messages have no peer who reads.
    let peer_reads = !facts.is_channel && !facts.is_saved_messages;
    let signature = if facts.is_channel {
        data.author_signature.clone()
    } else {
        String::new()
    };
    BubbleContent {
        blocks: blocks(data),
        preview: preview(data),
        is_protected: chat.has_protected_content(),
        edited: data.edit_date > 0,
        signature,
        views: views(data).filter(|_| facts.is_channel),
        time: clock_time(data.date),
        delivery: delivery(data, chat.last_read_outbox_id(), peer_reads),
        ..BubbleContent::default()
    }
}

fn preview(data: &MessageData) -> Option<PreviewContent> {
    let MessageContentData::Text(text, Some(preview)) = &data.content else {
        return None;
    };
    Some(PreviewContent {
        needs_confirmation: preview.needs_confirmation(text),
        data: (**preview).clone(),
    })
}

fn avatar_slot(has_names: bool, group: MessageGroupPosition) -> AvatarSlot {
    match (has_names, group) {
        (false, _) => AvatarSlot::None,
        (true, MessageGroupPosition::Last | MessageGroupPosition::Single) => AvatarSlot::Avatar,
        (true, _) => AvatarSlot::Space,
    }
}

/// Returns who the screen reader names for a message.
fn author(
    chat: &Chat,
    sender: Option<&glib::Object>,
    facts: ChatFacts,
    is_outgoing: bool,
) -> String {
    if is_outgoing {
        gettext("You")
    } else if facts.is_group {
        sender.map_or_else(String::new, sender_name)
    } else {
        chat_title(chat, facts.is_saved_messages)
    }
}

fn blocks(data: &MessageData) -> Vec<Block> {
    let text = match &data.content {
        MessageContentData::Text(text, _) => return to_blocks(text),
        MessageContentData::Unsupported(Summary::Unsupported) => {
            gettext("Unsupported message. Update Telegraph to see it.")
        }
        MessageContentData::Unsupported(summary) => summary_text(summary, data.is_outgoing),
    };
    vec![Block::Paragraph(vec![Span {
        text,
        ..Span::default()
    }])]
}

/// `peer_reads` is `false` if the chat can only tell if the message was sent at all.
fn delivery(data: &MessageData, last_read_outbox_id: i64, peer_reads: bool) -> Option<Delivery> {
    let is_shown = data.is_outgoing && (peer_reads || data.send_state != SendState::Sent);
    is_shown.then(|| Delivery::of(data.send_state, data.id, last_read_outbox_id))
}

fn views(data: &MessageData) -> Option<i32> {
    data.interaction_info
        .as_ref()
        .map(|info| info.view_count)
        .filter(|&count| count > 0)
}

/// A sender is a `User`, or a `Chat` for a channel or an anonymous administrator.
pub fn sender_name(sender: &glib::Object) -> String {
    if let Some(user) = sender.downcast_ref::<User>() {
        user.display_name()
    } else {
        sender
            .downcast_ref::<Chat>()
            .map_or_else(String::new, Chat::title)
    }
}

pub(super) fn accent_color_id(sender: &glib::Object) -> i32 {
    sender
        .downcast_ref::<User>()
        .map(User::accent_color_id)
        .or_else(|| sender.downcast_ref::<Chat>().map(Chat::accent_color_id))
        .unwrap_or_default()
}

// ponytail: IDs above 6 are custom colors of `updateAccentColors`; they take one of the
// fixed colors here. Apply that update if the exact fallback color matters.
pub fn accent_class(accent_color_id: i32) -> &'static str {
    let index = usize::try_from(accent_color_id).unwrap_or_default();
    ACCENT_CLASSES[index % ACCENT_CLASSES.len()]
}

#[cfg(test)]
mod tests {
    use telegraph_core::{ChatData, ChatKind, GroupPosition, UserData};

    use super::*;

    const MY_ID: i64 = 1;
    const GROUP: ChatKind = ChatKind::BasicGroup { basic_group_id: 5 };
    const CHANNEL: ChatKind = ChatKind::Supergroup {
        supergroup_id: 5,
        is_channel: true,
    };

    fn chat(kind: ChatKind) -> Chat {
        let data = ChatData {
            id: 7,
            kind,
            title: "News".to_owned(),
            ..ChatData::default()
        };
        // The row does not read the related object.
        Chat::new(data, glib::Object::new())
    }

    fn message(is_outgoing: bool, group: GroupPosition) -> Message {
        let data = MessageData {
            id: 3,
            is_outgoing,
            author_signature: "Ada".to_owned(),
            ..MessageData::default()
        };
        let sender = User::new(UserData {
            id: 2,
            first_name: "Ada".to_owned(),
            accent_color_id: 5,
            ..UserData::default()
        });
        let message = Message::new(data, Some(sender.upcast()));
        message.set_group(group);
        message
    }

    #[test]
    fn a_group_names_the_first_and_pictures_the_last_message() {
        let cases = [
            (GroupPosition::First, true, AvatarSlot::Space),
            (GroupPosition::Middle, false, AvatarSlot::Space),
            (GroupPosition::Last, false, AvatarSlot::Avatar),
            (GroupPosition::Single, true, AvatarSlot::Avatar),
        ];
        for (group, has_name, avatar) in cases {
            let row = RowContent::of(&chat(GROUP), &message(false, group), MY_ID, &|_| None);
            let name = has_name.then(|| ("Ada".to_owned(), "accent-blue"));
            assert_eq!((row.bubble.sender, row.avatar), (name, avatar), "{group:?}");
        }
    }

    #[test]
    fn an_outgoing_message_has_no_name_and_no_avatar() {
        let row = RowContent::of(
            &chat(GROUP),
            &message(true, GroupPosition::Single),
            MY_ID,
            &|_| None,
        );
        assert_eq!((row.bubble.sender, row.avatar), (None, AvatarSlot::None));
        assert!(row.bubble.is_outgoing);
        assert_eq!(row.bubble.delivery, Some(Delivery::Sent));
        assert_eq!(row.bubble.signature, "");
    }

    #[test]
    fn a_channel_post_is_on_the_start_side_with_its_signature() {
        let row = RowContent::of(
            &chat(CHANNEL),
            &message(true, GroupPosition::Single),
            MY_ID,
            &|_| None,
        );
        assert!(!row.bubble.is_outgoing);
        assert_eq!(row.avatar, AvatarSlot::None);
        assert_eq!(row.bubble.delivery, None);
        assert_eq!(row.bubble.signature, "Ada");
        assert_eq!(row.author, "News");
    }

    #[test]
    fn every_accent_color_id_has_a_class() {
        assert_eq!(accent_class(0), "accent-red");
        assert_eq!(accent_class(7), "accent-red");
        assert_eq!(accent_class(-1), "accent-red");
    }
}
