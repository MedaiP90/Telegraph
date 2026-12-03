// SPDX-License-Identifier: GPL-3.0-or-later

//! The forward header and the reply preview of a message.

use gettextrs::gettext;
use gtk::glib;
use telegraph_core::tdlib::enums::MessageReplyTo;
use telegraph_core::tdlib::types::MessageReplyToMessage;
use telegraph_core::{
    MessageData, MessageSender, Origin, forward_origin, message_summary, visible_text,
};

use super::content::{PeerLookup, accent_class, accent_color_id, sender_name};
use crate::session::{Replied, summary_text};
use crate::ui::message_bubble::{ForwardHeader, ForwardLink};
use crate::ui::reply_preview::ReplyContent;

/// Returns the header of a forwarded or imported message.
pub(super) fn forward_header(data: &MessageData, peer: &PeerLookup) -> Option<ForwardHeader> {
    let origin = forward_origin(data.forward_info.as_ref(), data.import_info.as_ref())?;
    let link = match origin {
        Origin::User(id) => Some(ForwardLink::User(id)),
        Origin::Chat { chat_id, .. } | Origin::Channel { chat_id, .. } => {
            Some(ForwardLink::Chat(chat_id))
        }
        Origin::HiddenUser(_) | Origin::Import(_) => None,
    };
    Some(ForwardHeader {
        name: origin_name(&origin, peer),
        link,
    })
}

/// Returns the preview of the answered message. `None` if the message answers no
/// message. TODO(M13): show replies to stories.
pub(super) fn reply_content(
    data: &MessageData,
    replied: Option<&Replied>,
    peer: &PeerLookup,
) -> Option<ReplyContent> {
    let Some(MessageReplyTo::Message(reply)) = &data.reply_to else {
        return None;
    };
    let is_gone = matches!(replied, Some(Replied::Deleted)) || reply.message_id == 0;
    // A reply to another chat carries enough to show, also without the original.
    if is_gone && reply.origin.is_none() && reply.quote.is_none() {
        return Some(ReplyContent {
            title: gettext("Deleted message"),
            ..ReplyContent::default()
        });
    }
    let sender = match replied {
        Some(Replied::Found { sender, .. }) => sender.as_ref(),
        _ => None,
    };
    let (text, is_quote) = reply_text(reply, replied);
    Some(ReplyContent {
        title: reply_title(data.chat_id, reply, sender, is_gone, peer),
        color: sender.map(|sender| accent_class(accent_color_id(sender))),
        // The label has one line.
        text: text.replace('\n', " "),
        is_quote,
        target: data.reply_target().filter(|_| !is_gone),
    })
}

/// Returns the name of the author, and the chat if the original is in another one.
fn reply_title(
    chat_id: i64,
    reply: &MessageReplyToMessage,
    sender: Option<&glib::Object>,
    is_gone: bool,
    peer: &PeerLookup,
) -> String {
    let name = sender.map(sender_name).or_else(|| {
        let origin = Origin::from(reply.origin.as_ref()?);
        Some(origin_name(&origin, peer))
    });
    let Some(name) = name else {
        return if is_gone {
            gettext("Deleted message")
        } else {
            gettext("Loading…")
        };
    };
    let is_other_chat = reply.chat_id != 0 && reply.chat_id != chat_id;
    let chat = is_other_chat
        .then(|| peer_name(MessageSender::Chat(reply.chat_id), peer))
        .filter(|chat| !chat.is_empty() && *chat != name);
    match chat {
        // Translators: {name} wrote a message in the chat {chat}.
        Some(chat) => gettext("{name} in {chat}")
            .replace("{name}", &name)
            .replace("{chat}", &chat),
        None => name,
    }
}

/// Returns the line below the title, and if it is a quote.
fn reply_text(reply: &MessageReplyToMessage, replied: Option<&Replied>) -> (String, bool) {
    if let Some(quote) = &reply.quote {
        return (visible_text(&quote.text), true);
    }
    let text = match replied {
        Some(Replied::Found { data, .. }) => {
            summary_text(&data.content.summary(), data.is_outgoing)
        }
        _ => reply.content.as_ref().map_or_else(String::new, |content| {
            summary_text(&message_summary(content), false)
        }),
    };
    (text, false)
}

/// Returns the name of an origin, with the signature of the author if there is one.
fn origin_name(origin: &Origin, peer: &PeerLookup) -> String {
    match origin {
        Origin::User(id) => peer_name(MessageSender::User(*id), peer),
        Origin::HiddenUser(name) | Origin::Import(name) => name.clone(),
        Origin::Chat { chat_id, signature } | Origin::Channel { chat_id, signature } => {
            let title = peer_name(MessageSender::Chat(*chat_id), peer);
            if signature.is_empty() {
                title
            } else {
                format!("{title} ({signature})")
            }
        }
    }
}

fn peer_name(id: MessageSender, peer: &PeerLookup) -> String {
    peer(id).map_or_else(String::new, |peer| sender_name(&peer))
}

#[cfg(test)]
mod tests {
    use telegraph_core::tdlib::{enums, types};
    use telegraph_core::{MessageContentData, Summary, UserData};

    use gtk::prelude::*;

    use super::*;
    use crate::session::User;

    const CHAT_ID: i64 = 7;

    fn reply(chat_id: i64, quote: Option<&str>) -> MessageData {
        let quote = quote.map(|text| types::TextQuote {
            text: types::FormattedText {
                text: text.to_owned(),
                entities: Vec::new(),
            },
            position: 0,
            is_manual: true,
        });
        let reply = MessageReplyToMessage {
            chat_id,
            message_id: 3,
            quote,
            checklist_task_id: 0,
            origin: None,
            origin_send_date: 0,
            content: None,
        };
        MessageData {
            chat_id: CHAT_ID,
            reply_to: Some(enums::MessageReplyTo::Message(reply)),
            ..MessageData::default()
        }
    }

    fn found() -> Replied {
        let sender = User::new(UserData {
            id: 2,
            first_name: "Ada".to_owned(),
            ..UserData::default()
        });
        Replied::Found {
            data: Box::new(MessageData {
                content: MessageContentData::Unsupported(Summary::Voice),
                ..MessageData::default()
            }),
            sender: Some(sender.upcast()),
        }
    }

    fn content(data: &MessageData, replied: &Replied) -> ReplyContent {
        reply_content(data, Some(replied), &|_| None).expect("the message is a reply")
    }

    #[test]
    fn a_reply_shows_the_author_and_the_summary() {
        let shown = content(&reply(CHAT_ID, None), &found());
        assert_eq!(shown.title, "Ada");
        assert_eq!(shown.text, "Voice message");
        assert_eq!((shown.is_quote, shown.target), (false, Some(3)));
    }

    #[test]
    fn a_quote_replaces_the_summary_on_one_line() {
        let shown = content(&reply(CHAT_ID, Some("one\ntwo")), &found());
        assert_eq!((shown.text.as_str(), shown.is_quote), ("one two", true));
    }

    #[test]
    fn a_deleted_original_cannot_be_opened() {
        let shown = content(&reply(CHAT_ID, None), &Replied::Deleted);
        assert_eq!(shown.title, "Deleted message");
        assert_eq!(shown.target, None);
    }

    #[test]
    fn an_original_in_another_chat_is_no_jump_target() {
        assert_eq!(content(&reply(8, None), &found()).target, None);
    }

    #[test]
    fn a_hidden_user_forward_has_a_name_and_no_link() {
        let data = MessageData {
            import_info: Some(types::MessageImportInfo {
                sender_name: "Ada".to_owned(),
                date: 1,
            }),
            ..MessageData::default()
        };
        let header = forward_header(&data, &|_| None);
        assert_eq!(
            header,
            Some(ForwardHeader {
                name: "Ada".to_owned(),
                link: None,
            })
        );
    }
}
