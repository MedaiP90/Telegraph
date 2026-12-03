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

    /// Sends `closeChat`, if the chat is open.
    pub(super) fn close(&self, chat_id: i64) {
        let Some(client) = self.0.take() else {
            return;
        };
        Runtime::global().spawn(async move {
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
