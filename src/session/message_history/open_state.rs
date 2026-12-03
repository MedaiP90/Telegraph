// SPDX-License-Identifier: GPL-3.0-or-later

//! Tells `TDLib` if a view shows a chat.

use std::cell::RefCell;

use telegraph_core::{Client, Runtime};

/// The client that got `openChat`. `None` while the chat is closed.
#[derive(Debug, Default)]
pub(super) struct OpenState(RefCell<Option<Client>>);

impl OpenState {
    /// Sends `openChat`. A second call does nothing.
    pub(super) fn open(&self, client: Client, chat_id: i64) {
        if self.0.borrow().is_some() {
            return;
        }
        self.0.replace(Some(client.clone()));
        Runtime::global().spawn(async move {
            if let Err(error) = client.open_chat(chat_id).await {
                tracing::warn!("cannot open the chat: {error}");
            }
        });
    }

    /// Sends `viewMessages`, if the chat is open.
    pub(super) fn view(&self, chat_id: i64, message_ids: Vec<i64>) {
        let Some(client) = self.0.borrow().clone() else {
            return;
        };
        Runtime::global().spawn(async move {
            send_viewed(&client, chat_id, message_ids).await;
        });
    }

    /// Sends `closeChat`, if the chat is open. The last viewed messages go first,
    /// because `TDLib` does not read them in a closed chat.
    pub(super) fn close(&self, chat_id: i64, viewed_ids: Vec<i64>) {
        let Some(client) = self.0.take() else {
            return;
        };
        Runtime::global().spawn(async move {
            send_viewed(&client, chat_id, viewed_ids).await;
            if let Err(error) = client.close_chat(chat_id).await {
                tracing::warn!("cannot close the chat: {error}");
            }
        });
    }

    /// Drops the open state without a request, for a client that is closed.
    pub(super) fn forget(&self) {
        self.0.take();
    }
}

async fn send_viewed(client: &Client, chat_id: i64, message_ids: Vec<i64>) {
    if message_ids.is_empty() {
        return;
    }
    if let Err(error) = client.view_messages(chat_id, message_ids).await {
        tracing::warn!("cannot mark the messages as read: {error}");
    }
}
