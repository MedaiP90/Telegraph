// SPDX-License-Identifier: GPL-3.0-or-later

//! The answered messages of the replies in a history. Each reply keeps its own copy.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use telegraph_core::tdlib::enums::MessageReplyTo;
use telegraph_core::{Client, MessageContentData, MessageData, Runtime};

use super::MessageHistory;
use crate::session::{Message, Replied};

impl MessageHistory {
    /// Gets the message that `message` answers, unless it is known or loads.
    ///
    /// Call it when a view shows the message. The result goes to `Message::replied`.
    pub fn load_replied(&self, client: Client, message: &Message) {
        if message.replied().is_some() || self.fill_replied_from_window(message) {
            return;
        }
        let data = message.data();
        // An ID of 0 is a message that `TDLib` does not know.
        let is_known = matches!(
            &data.reply_to,
            Some(MessageReplyTo::Message(reply)) if reply.message_id != 0
        );
        if !is_known {
            return;
        }
        message.set_replied(Some(Replied::Loading));
        let history = self.downgrade();
        let message = message.downgrade();
        glib::spawn_future_local(async move {
            let result = request_replied(client, data.chat_id, data.id).await;
            let (Some(history), Some(message)) = (history.upgrade(), message.upgrade()) else {
                return;
            };
            // A deletion that arrived meanwhile is newer than the answer.
            if message.replied() == Some(Replied::Loading) {
                message.set_replied(result.map(|found| history.replied_of(found)));
            }
        });
    }

    /// Uses the loaded copy of the answered message. `false` if the window has none.
    pub(super) fn fill_replied_from_window(&self, message: &Message) -> bool {
        let Some(target) = message.reply_target().and_then(|id| self.message(id)) else {
            return false;
        };
        message.set_replied(Some(Replied::Found {
            data: Box::new(target.data()),
            sender: target.sender(),
        }));
        true
    }

    /// Gives the new content of an answered message to its replies.
    pub(super) fn edit_replied_content(&self, id: i64, content: &MessageContentData) {
        for reply in self.replies_to(&[id]) {
            if let Some(Replied::Found { mut data, sender }) = reply.replied() {
                data.content = content.clone();
                reply.set_replied(Some(Replied::Found { data, sender }));
            }
        }
    }

    /// Tells the replies to these messages that their original is gone.
    pub(super) fn mark_replied_deleted(&self, ids: &[i64]) {
        for reply in self.replies_to(ids) {
            reply.set_replied(Some(Replied::Deleted));
        }
    }

    fn replies_to(&self, ids: &[i64]) -> Vec<Message> {
        // The borrow ends before the replies notify their views.
        self.imp().window.borrow().replies_to(ids)
    }

    fn replied_of(&self, found: Option<MessageData>) -> Replied {
        found.map_or(Replied::Deleted, |data| Replied::Found {
            sender: self.sender_object(data.sender),
            data: Box::new(data),
        })
    }
}

/// Requests the answered message on the runtime. `None` if the request fails, so that a
/// later call can try again.
async fn request_replied(
    client: Client,
    chat_id: i64,
    message_id: i64,
) -> Option<Option<MessageData>> {
    let request = async move { client.replied_message(chat_id, message_id).await };
    match Runtime::global().spawn(request).await {
        Ok(Ok(found)) => Some(found),
        Ok(Err(error)) => {
            tracing::warn!("cannot load an answered message: {error}");
            None
        }
        Err(error) => {
            tracing::warn!("reply task failed: {error}");
            None
        }
    }
}
