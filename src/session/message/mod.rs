// SPDX-License-Identifier: GPL-3.0-or-later

//! The `Message` model item and its `GObject` types.

mod imp;

use std::time::Duration;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use telegraph_core::tdlib::{enums, types};
use telegraph_core::{
    GroupPosition, ItemLayout, LayoutEntry, LocalInstant, MessageContentData, MessageData,
    SendState, SponsoredData, Summary,
};

use super::local_time::local_instant;
use super::notify::notify_changed;

/// Progress of an outgoing message.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, glib::Enum)]
#[enum_type(name = "TelegraphMessageSendState")]
pub enum MessageSendState {
    #[default]
    Sent,
    Pending,
    Failed,
}

/// The place of a message in its group of messages of one sender.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, glib::Enum)]
#[enum_type(name = "TelegraphMessageGroupPosition")]
pub enum MessageGroupPosition {
    First,
    Middle,
    Last,
    #[default]
    Single,
}

impl MessageGroupPosition {
    /// Tells if no message of the same group comes before this one.
    pub fn starts_group(self) -> bool {
        matches!(self, Self::First | Self::Single)
    }
}

impl From<GroupPosition> for MessageGroupPosition {
    fn from(position: GroupPosition) -> Self {
        match position {
            GroupPosition::First => Self::First,
            GroupPosition::Middle => Self::Middle,
            GroupPosition::Last => Self::Last,
            GroupPosition::Single => Self::Single,
        }
    }
}

/// Content of a message, as a boxed value for properties.
#[derive(Clone, Debug, PartialEq, glib::Boxed)]
#[boxed_type(name = "TelegraphMessageContent")]
pub struct MessageContent(pub MessageContentData);

/// The message or story that a message answers.
#[derive(Clone, Debug, PartialEq, glib::Boxed)]
#[boxed_type(name = "TelegraphReplyTo", nullable)]
pub struct ReplyTo(pub enums::MessageReplyTo);

/// Where a forwarded message comes from.
#[derive(Clone, Debug, PartialEq, glib::Boxed)]
#[boxed_type(name = "TelegraphForwardInfo", nullable)]
pub struct ForwardInfo(pub types::MessageForwardInfo);

/// The answered message of a reply, as far as the history knows it.
#[derive(Clone, Debug, PartialEq, glib::Boxed)]
#[boxed_type(name = "TelegraphReplied", nullable)]
pub enum Replied {
    Loading,
    Found {
        data: Box<MessageData>,
        /// The `User` or `Chat` that sent it.
        sender: Option<glib::Object>,
    },
    Deleted,
}

/// The sponsored message that shows below a message.
#[derive(Clone, Debug, PartialEq, glib::Boxed)]
#[boxed_type(name = "TelegraphSponsored", nullable)]
pub struct Sponsored(pub SponsoredData);

/// Views, forwards, replies, and reactions of a message.
#[derive(Clone, Debug, PartialEq, glib::Boxed)]
#[boxed_type(name = "TelegraphInteractionInfo", nullable)]
pub struct InteractionInfo(pub types::MessageInteractionInfo);

impl From<SendState> for MessageSendState {
    fn from(state: SendState) -> Self {
        match state {
            SendState::Sent => Self::Sent,
            SendState::Pending => Self::Pending,
            SendState::Failed => Self::Failed,
        }
    }
}

/// How long the target of a jump stays highlighted.
const HIGHLIGHT_TIME: Duration = Duration::from_millis(1500);

glib::wrapper! {
    /// A message of a chat.
    pub struct Message(ObjectSubclass<imp::Message>);
}

impl Message {
    /// Creates a message from its data and the user or chat that sent it.
    pub fn new(data: MessageData, sender: Option<glib::Object>) -> Self {
        let message: Self = glib::Object::new();
        message.imp().data.replace(data);
        message
            .imp()
            .sender
            .set(sender)
            .expect("internal error: a new message has no sender");
        message
    }

    /// Changes the data and notifies the properties that changed.
    pub fn change(&self, edit: impl FnOnce(&mut MessageData)) {
        // The copy keeps the cell free while `edit` runs.
        let mut new = self.imp().data.borrow().clone();
        edit(&mut new);
        let old = self.imp().data.replace(new);
        if old.content != self.imp().data.borrow().content {
            self.set_spoilers_revealed(false);
        }
        if old.reply_to != self.imp().data.borrow().reply_to {
            self.set_replied(None);
        }
        // The handlers run when `_freeze` drops, after the borrow of the data ends.
        let _freeze = self.freeze_notify();
        let new = self.imp().data.borrow();
        notify_changed(self, &changed_properties(&old, &new));
    }

    /// Highlights the message for a short time.
    pub fn highlight(&self) {
        if self.is_highlighted() {
            return;
        }
        self.set_is_highlighted(true);
        let message = self.downgrade();
        glib::timeout_add_local_once(HIGHLIGHT_TIME, move || {
            if let Some(message) = message.upgrade() {
                message.set_is_highlighted(false);
            }
        });
    }

    /// Sets what the history knows about the answered message.
    pub fn set_replied(&self, replied: Option<Replied>) {
        if *self.imp().replied.borrow() != replied {
            self.imp().replied.replace(replied);
            self.notify_replied();
        }
    }

    /// Sets the sponsored message below the row. The history sets it.
    pub fn set_sponsored(&self, sponsored: Option<Sponsored>) {
        if *self.imp().sponsored.borrow() != sponsored {
            self.imp().sponsored.replace(sponsored);
            self.notify_sponsored();
        }
    }

    /// Returns the identifier of the answered message, if it is in the same chat.
    pub fn reply_target(&self) -> Option<i64> {
        self.imp().data.borrow().reply_target()
    }

    /// Sets the separators of the row.
    pub fn set_layout(&self, layout: ItemLayout) {
        let old = self.imp().layout.replace(layout);
        notify_changed(
            self,
            &[
                ("starts-day", old.starts_day != layout.starts_day),
                ("starts-unread", old.starts_unread != layout.starts_unread),
            ],
        );
    }

    /// Returns a copy of all the data of the message.
    pub fn data(&self) -> MessageData {
        self.imp().data.borrow().clone()
    }

    /// Sets the place of the message in its group.
    pub fn set_group(&self, position: GroupPosition) {
        let position = MessageGroupPosition::from(position);
        if self.imp().group.replace(position) != position {
            self.notify_group_position();
        }
    }

    /// Returns what the layout of the history needs to know about the message.
    pub fn layout_entry(&self) -> LayoutEntry {
        let data = self.imp().data.borrow();
        // A date that is not valid keeps UTC.
        let utc = LocalInstant {
            unix: data.date,
            utc_offset: 0,
        };
        LayoutEntry {
            id: data.id,
            sent: glib::DateTime::from_unix_local(data.date)
                .map_or(utc, |time| local_instant(&time)),
            sender: data.sender,
            is_service: matches!(
                data.content,
                MessageContentData::Unsupported(Summary::Service(_))
            ),
        }
    }
}

fn changed_properties(old: &MessageData, new: &MessageData) -> [(&'static str, bool); 16] {
    [
        ("id", old.id != new.id),
        ("chat-id", old.chat_id != new.chat_id),
        ("date", old.date != new.date),
        ("edit-date", old.edit_date != new.edit_date),
        ("is-outgoing", old.is_outgoing != new.is_outgoing),
        ("send-state", old.send_state != new.send_state),
        ("content", old.content != new.content),
        ("reply-to", old.reply_to != new.reply_to),
        ("forward-info", old.forward_info != new.forward_info),
        (
            "interaction-info",
            old.interaction_info != new.interaction_info,
        ),
        ("media-album-id", old.media_album_id != new.media_album_id),
        ("is-pinned", old.is_pinned != new.is_pinned),
        (
            "author-signature",
            old.author_signature != new.author_signature,
        ),
        (
            "via-bot-user-id",
            old.via_bot_user_id != new.via_bot_user_id,
        ),
        (
            "contains-unread-mention",
            old.contains_unread_mention != new.contains_unread_mention,
        ),
        (
            "unread-reaction-count",
            old.unread_reaction_count != new.unread_reaction_count,
        ),
    ]
}
