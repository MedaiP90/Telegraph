// SPDX-License-Identifier: GPL-3.0-or-later

//! The state of an outgoing message, as the chat list and the message bubbles show it.

use gettextrs::gettext;
use gtk::prelude::*;
use telegraph_core::SendState;

/// State of an outgoing message.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Delivery {
    Pending,
    Failed,
    Sent,
    Read,
}

impl Delivery {
    /// Returns the state of an outgoing message. The peer read all messages up to
    /// `last_read_outbox_id`.
    pub(super) fn of(send_state: SendState, id: i64, last_read_outbox_id: i64) -> Self {
        match send_state {
            SendState::Pending => Self::Pending,
            SendState::Failed => Self::Failed,
            SendState::Sent if id <= last_read_outbox_id => Self::Read,
            SendState::Sent => Self::Sent,
        }
    }

    /// Returns the translated name of the state.
    pub(super) fn description(self) -> String {
        match self {
            Self::Pending => gettext("Sending"),
            Self::Failed => gettext("Not sent"),
            Self::Sent => gettext("Sent"),
            Self::Read => gettext("Read"),
        }
    }

    fn icon_name(self) -> &'static str {
        match self {
            Self::Pending => "document-open-recent-symbolic",
            Self::Failed => "dialog-error-symbolic",
            Self::Sent => "object-select-symbolic",
            Self::Read => "check-double-symbolic",
        }
    }

    /// Shows the state in the image. Without a state, the image hides.
    pub(super) fn show_in(delivery: Option<Self>, image: &gtk::Image) {
        image.set_visible(delivery.is_some());
        let Some(delivery) = delivery else {
            return;
        };
        image.set_icon_name(Some(delivery.icon_name()));
        image.set_tooltip_text(Some(&delivery.description()));
        if delivery == Self::Failed {
            image.add_css_class("error");
        } else {
            image.remove_css_class("error");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sent_message_is_read_up_to_the_read_position() {
        assert_eq!(Delivery::of(SendState::Sent, 5, 5), Delivery::Read);
        assert_eq!(Delivery::of(SendState::Sent, 6, 5), Delivery::Sent);
        assert_eq!(Delivery::of(SendState::Pending, 5, 5), Delivery::Pending);
        assert_eq!(Delivery::of(SendState::Failed, 5, 5), Delivery::Failed);
    }
}
