// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphMessageBubble` widget: the sender, content, and metadata of a message.

mod forward;
mod imp;
mod trailing_layout;

use gtk::glib;
use gtk::subclass::prelude::*;
use telegraph_core::Block;

use crate::session::{MessageGroupPosition, Session};
use crate::ui::composer::Selection;
use crate::ui::delivery::Delivery;
use crate::ui::link_preview_card::PreviewContent;
use crate::ui::reply_preview::ReplyContent;
pub use forward::{ForwardHeader, ForwardLink};

/// All the values that a bubble shows.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
#[expect(clippy::struct_excessive_bools, reason = "independent facts")]
pub(super) struct BubbleContent {
    /// Name above the text, and the style class of its color.
    pub(super) sender: Option<(String, &'static str)>,
    /// First author of a forwarded message.
    pub(super) forward: Option<ForwardHeader>,
    /// The answered message.
    pub(super) reply: Option<ReplyContent>,
    pub(super) blocks: Vec<Block>,
    /// The card of a link in the text.
    pub(super) preview: Option<PreviewContent>,
    /// The chat does not let the user copy the text.
    pub(super) is_protected: bool,
    pub(super) spoilers_revealed: bool,
    /// One bit for each expandable quote.
    pub(super) expanded_quotes: u64,
    pub(super) edited: bool,
    /// Signature of the author of a channel post. Can be empty.
    pub(super) signature: String,
    /// View count of a channel post.
    pub(super) views: Option<i32>,
    pub(super) time: String,
    pub(super) delivery: Option<Delivery>,
    /// The bubble is on the end side.
    pub(super) is_outgoing: bool,
    pub(super) group: MessageGroupPosition,
}

glib::wrapper! {
    /// Shows one message. Its style classes give the side and the place in the group.
    pub struct TelegraphMessageBubble(ObjectSubclass<imp::TelegraphMessageBubble>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl TelegraphMessageBubble {
    /// Shows the content. A text that did not change keeps its selection.
    pub(super) fn show_content(&self, content: &BubbleContent) {
        self.imp().show_content(content);
    }

    /// Loads the photo of the link preview card, if the content has one.
    pub(super) fn show_preview_photo(&self, session: &Session) {
        self.imp().show_preview_photo(session);
    }

    /// Returns the text that the user selected in the message.
    pub(super) fn selected_text(&self) -> Option<Selection> {
        self.imp().selected_text()
    }
}
