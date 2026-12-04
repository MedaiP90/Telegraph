// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `MessageHistory`.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashSet;
use std::fmt;
use std::sync::OnceLock;

use gtk::glib::prelude::*;
use gtk::glib::subclass::Signal;
use gtk::glib::subclass::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};
use telegraph_core::{MessageData, MessageSender};

use super::open_state::OpenState;
use super::read_batch::ReadBatch;
use super::sponsored_ads::SponsoredAds;
use super::window::MessageWindow;
use crate::session::{Chat, Message};

/// Signal that tells the end of a page.
pub(super) const LOAD_FINISHED: &str = "load-finished";
/// Signal that tells that sponsored messages arrived.
pub(super) const SPONSORED_LOADED: &str = "sponsored-loaded";
/// Signal that tells the ID of a message that is deleted for good.
pub(super) const MESSAGE_DELETED: &str = "message-deleted";

/// Returns the `User` or `Chat` object of a sender.
pub(super) struct SenderResolver(pub(super) Box<dyn Fn(MessageSender) -> Option<glib::Object>>);

impl fmt::Debug for SenderResolver {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SenderResolver")
    }
}

/// What happens while a page loads, so that the answer cannot undo it.
#[derive(Debug, Default)]
pub(super) struct Loading {
    /// Messages that the page added until now.
    pub(super) added: usize,
    /// Messages that were deleted. An old answer can still have them.
    pub(super) deleted: HashSet<i64>,
    /// New messages that wait until the window reaches the end of the chat.
    pub(super) arrived: Vec<MessageData>,
}

#[derive(Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::MessageHistory)]
pub struct MessageHistory {
    /// `MessageHistory::new` sets it.
    pub(super) chat: OnceCell<Chat>,
    /// `MessageHistory::new` sets it.
    pub(super) resolve_sender: OnceCell<SenderResolver>,
    /// The loaded messages. They must match each `items-changed` signal.
    pub(super) window: RefCell<MessageWindow>,
    /// First unread message ID at the time the history opened. 0 if all were read.
    pub(super) unread_from_id: Cell<i64>,
    /// The chat has messages before the window.
    #[property(get)]
    pub(super) has_older: Cell<bool>,
    /// The chat has messages after the window.
    #[property(get)]
    pub(super) has_newer: Cell<bool>,
    /// `Some` while a page loads.
    pub(super) loading: RefCell<Option<Loading>>,
    /// Changes when the window is cleared. An answer for an old window is dropped.
    pub(super) generation: Cell<u32>,
    pub(super) open_state: OpenState,
    pub(super) read_batch: RefCell<ReadBatch>,
    pub(super) sponsored: RefCell<SponsoredAds>,
}

#[glib::object_subclass]
impl ObjectSubclass for MessageHistory {
    const NAME: &'static str = "TelegraphMessageHistory";
    type Type = super::MessageHistory;
    type Interfaces = (gio::ListModel,);
}

#[glib::derived_properties]
impl ObjectImpl for MessageHistory {
    fn signals() -> &'static [Signal] {
        static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
        SIGNALS.get_or_init(|| {
            vec![
                Signal::builder(LOAD_FINISHED).build(),
                Signal::builder(SPONSORED_LOADED).build(),
                Signal::builder(MESSAGE_DELETED)
                    .param_types([i64::static_type()])
                    .build(),
            ]
        })
    }

    fn dispose(&self) {
        // `TDLib` must not keep a chat open that no view shows.
        self.obj().close_chat();
    }
}

impl ListModelImpl for MessageHistory {
    fn item_type(&self) -> glib::Type {
        Message::static_type()
    }

    fn n_items(&self) -> u32 {
        super::model_index(self.window.borrow().len())
    }

    fn item(&self, position: u32) -> Option<glib::Object> {
        let position = usize::try_from(position).ok()?;
        self.window.borrow().get(position).map(Cast::upcast)
    }
}
