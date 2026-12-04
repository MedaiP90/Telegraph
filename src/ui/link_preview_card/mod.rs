// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphLinkPreviewCard` widget: what a link of a message points to.

mod imp;

use gtk::glib;
use gtk::subclass::prelude::*;
use telegraph_core::LinkPreviewData;

use crate::session::{Session, summary_text};

/// All the values that a card shows.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PreviewContent {
    pub data: LinkPreviewData,
    /// The card asks before it opens the address.
    pub needs_confirmation: bool,
}

impl PreviewContent {
    /// Returns the type of a media that the card cannot play. Empty if there is none.
    fn media_label(&self) -> String {
        // The direction changes only the label of a call, which is not a media.
        self.data
            .media
            .as_ref()
            .map_or_else(String::new, |media| summary_text(media, false))
    }

    /// Returns the text that a screen reader reads for the card.
    pub fn description(&self) -> String {
        let data = &self.data;
        [
            data.site_name.clone(),
            data.title.clone(),
            self.media_label(),
        ]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
    }
}

glib::wrapper! {
    /// The site name, title, description, and photo of a link. A click opens the link.
    pub struct TelegraphLinkPreviewCard(ObjectSubclass<imp::TelegraphLinkPreviewCard>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphLinkPreviewCard {
    /// Shows the texts of the content. `None` empties the card.
    pub fn set_content(&self, content: Option<&PreviewContent>) {
        self.imp().set_content(content);
    }

    /// Shows the photo of the content, after its download if necessary.
    pub fn show_photo(&self, session: &Session) {
        self.imp().show_photo(session);
    }
}
