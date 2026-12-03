// SPDX-License-Identifier: GPL-3.0-or-later

//! The summary of the last message of a chat, as a boxed value for properties.

use gtk::glib;
use telegraph_core::MessagePreviewData;

/// What the chat list shows about the last message.
#[derive(Clone, Debug, Eq, PartialEq, glib::Boxed)]
#[boxed_type(name = "TelegraphMessagePreview", nullable)]
pub struct MessagePreview(pub MessagePreviewData);
