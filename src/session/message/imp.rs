// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `Message`.

use std::cell::{Cell, OnceCell, RefCell};

use gtk::glib;
use gtk::glib::prelude::*;
use gtk::glib::subclass::prelude::*;
use telegraph_core::{ItemLayout, MessageData};

use super::{
    ForwardInfo, InteractionInfo, MessageContent, MessageGroupPosition, MessageSendState, Replied,
    ReplyTo, Sponsored,
};

#[derive(Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::Message)]
pub struct Message {
    /// The properties of the message read this value. `Message::change` replaces it.
    #[property(name = "id", type = i64, get = |imp: &Self| imp.data.borrow().id)]
    #[property(name = "chat-id", type = i64, get = |imp: &Self| imp.data.borrow().chat_id)]
    #[property(name = "date", type = i64, get = |imp: &Self| imp.data.borrow().date)]
    #[property(name = "edit-date", type = i64, get = |imp: &Self| imp.data.borrow().edit_date)]
    #[property(name = "is-outgoing", type = bool,
        get = |imp: &Self| imp.data.borrow().is_outgoing)]
    #[property(name = "send-state", type = MessageSendState,
        get = |imp: &Self| MessageSendState::from(imp.data.borrow().send_state),
        builder(MessageSendState::default()))]
    #[property(name = "content", type = MessageContent,
        get = |imp: &Self| MessageContent(imp.data.borrow().content.clone()))]
    #[property(name = "reply-to", type = Option<ReplyTo>,
        get = |imp: &Self| imp.data.borrow().reply_to.clone().map(ReplyTo))]
    #[property(name = "forward-info", type = Option<ForwardInfo>,
        get = |imp: &Self| imp.data.borrow().forward_info.clone().map(ForwardInfo))]
    #[property(name = "interaction-info", type = Option<InteractionInfo>,
        get = |imp: &Self| imp.data.borrow().interaction_info.clone().map(InteractionInfo))]
    #[property(name = "media-album-id", type = i64,
        get = |imp: &Self| imp.data.borrow().media_album_id)]
    #[property(name = "is-pinned", type = bool, get = |imp: &Self| imp.data.borrow().is_pinned)]
    #[property(name = "author-signature", type = String,
        get = |imp: &Self| imp.data.borrow().author_signature.clone())]
    #[property(name = "via-bot-user-id", type = i64,
        get = |imp: &Self| imp.data.borrow().via_bot_user_id)]
    #[property(name = "contains-unread-mention", type = bool,
        get = |imp: &Self| imp.data.borrow().contains_unread_mention)]
    #[property(name = "unread-reaction-count", type = i32,
        get = |imp: &Self| imp.data.borrow().unread_reaction_count)]
    pub(super) data: RefCell<MessageData>,
    /// The `User` or `Chat` that sent the message. `None` if `TDLib` did not send it.
    #[property(get, type = Option<glib::Object>)]
    pub(super) sender: OnceCell<Option<glib::Object>>,
    /// The answered message. The history sets it.
    #[property(get, type = Option<Replied>)]
    pub(super) replied: RefCell<Option<Replied>>,
    /// The sponsored message below the row. The history sets it.
    #[property(get, type = Option<Sponsored>)]
    pub(super) sponsored: RefCell<Option<Sponsored>>,
    /// The separators of the row. The history sets them.
    #[property(name = "starts-day", type = bool, get = |imp: &Self| imp.layout.get().starts_day)]
    #[property(name = "starts-unread", type = bool,
        get = |imp: &Self| imp.layout.get().starts_unread)]
    pub(super) layout: Cell<ItemLayout>,
    /// The place in the group of the sender. The history sets it.
    #[property(name = "group-position", type = MessageGroupPosition,
        get = |imp: &Self| imp.group.get(), builder(MessageGroupPosition::default()))]
    pub(super) group: Cell<MessageGroupPosition>,
    /// A view shows the message as the target of a jump.
    #[property(get, set)]
    is_highlighted: Cell<bool>,
    /// The user asked to see the hidden text. A new content hides it again.
    #[property(get, set)]
    spoilers_revealed: Cell<bool>,
    /// One bit for each expandable quote that the user expanded.
    #[property(get, set)]
    expanded_quotes: Cell<u64>,
}

#[glib::object_subclass]
impl ObjectSubclass for Message {
    const NAME: &'static str = "TelegraphMessage";
    type Type = super::Message;
}

#[glib::derived_properties]
impl ObjectImpl for Message {}
