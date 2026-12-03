// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphReplyPreview` widget: the answered message above the text of a reply.

mod imp;

use gettextrs::gettext;
use gtk::glib;
use gtk::subclass::prelude::*;

/// All the values that a preview shows.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ReplyContent {
    /// Author of the original, or why there is none.
    pub title: String,
    /// Style class of the color of the author.
    pub color: Option<&'static str>,
    /// Summary or quote of the original. Can be empty.
    pub text: String,
    pub is_quote: bool,
    /// Message to go to. `None` if the preview cannot jump.
    pub target: Option<i64>,
}

impl ReplyContent {
    /// Returns the text that a screen reader reads for the preview.
    pub fn description(&self) -> String {
        if self.text.is_empty() {
            return self.title.clone();
        }
        // The text goes last: it can contain a placeholder.
        gettext("Reply to {name}: {text}")
            .replace("{name}", &self.title)
            .replace("{text}", &self.text)
    }
}

glib::wrapper! {
    /// A button that goes to the answered message. It activates `chat.jump-to-message`.
    pub struct TelegraphReplyPreview(ObjectSubclass<imp::TelegraphReplyPreview>)
        @extends gtk::Button, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphReplyPreview {
    /// Shows the content. `None` hides the widget.
    pub fn set_content(&self, content: Option<&ReplyContent>) {
        self.imp().set_content(content);
    }
}
