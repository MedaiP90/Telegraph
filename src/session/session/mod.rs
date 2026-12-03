// SPDX-License-Identifier: GPL-3.0-or-later

//! The `Session` type: one Telegram account and its `TDLib` client.

mod imp;
mod info_store;

use std::time::Duration;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use telegraph_core::{
    AuthorizationState as AuthorizationData, ChatListId, Client, CodeInfo, Runtime,
};

use super::{Chat, ChatListModel, User};

/// Time that `close` waits for `TDLib` to report that the client is closed.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(5);

glib::wrapper! {
    /// One Telegram account. It reads the `TDLib` updates on the main loop.
    pub struct Session(ObjectSubclass<imp::Session>);
}

impl Session {
    /// Creates the session of the account with the given index and starts its `TDLib` client.
    pub fn new(index: u32) -> Self {
        glib::Object::builder().property("index", index).build()
    }

    /// Returns the `TDLib` client of the account. Clones share the same client.
    pub fn client(&self) -> Client {
        self.imp().client()
    }

    /// Returns how Telegram sent the login code, while the account waits for it.
    pub fn code_info(&self) -> Option<CodeInfo> {
        self.imp().code_info()
    }

    /// Returns the current state with its data. `None` until `TDLib` sends the first state.
    pub fn authorization_data(&self) -> Option<AuthorizationData> {
        self.imp().authorization_data()
    }

    /// Returns the user with the ID, if `TDLib` sent it.
    pub fn user(&self, id: i64) -> Option<User> {
        self.imp().info.user(id)
    }

    /// Returns the user with the ID. An unknown ID gives a placeholder and a warning.
    pub fn user_or_placeholder(&self, id: i64) -> User {
        self.imp().info.user_or_placeholder(id)
    }

    /// Returns the user of the account. `None` until `TDLib` sends it.
    pub fn me(&self) -> Option<User> {
        self.imp().info.me()
    }

    /// Returns the chat with the ID, if `TDLib` sent it.
    pub fn chat(&self, id: i64) -> Option<Chat> {
        self.imp().chats.chat(id)
    }

    /// Returns the sorted model of a chat list. Each call gives the same object.
    pub fn chat_list(&self, id: ChatListId) -> ChatListModel {
        self.imp().chats.list(id)
    }

    /// Starts the task that applies the updates of the client. A second call does nothing.
    pub fn start(&self) {
        let Some(updates) = self.imp().take_updates() else {
            return;
        };
        // The task holds a weak reference: it must not keep the session alive.
        let session = self.downgrade();
        let task = glib::spawn_future_local(async move {
            while let Ok(update) = updates.recv().await {
                let Some(session) = session.upgrade() else {
                    break;
                };
                session.imp().handle_update(update);
            }
        });
        self.imp().set_update_task(task);
    }

    /// Closes the client and waits until `TDLib` reports that it is closed.
    ///
    /// The wait ends after `CLOSE_TIMEOUT`, so a broken client cannot block the exit.
    pub async fn close(&self) {
        self.imp().set_closing();
        if self.authorization_state() == super::AuthorizationState::Closed {
            return;
        }
        let client = self.client();
        let account = self.index();
        let result = Runtime::global()
            .spawn(async move { client.close().await })
            .await;
        match result {
            Ok(Ok(())) => {}
            Ok(Err(error)) => tracing::warn!(account, "cannot close the client: {error}"),
            Err(error) => tracing::warn!(account, "close task failed: {error}"),
        }
        let Some(task) = self.imp().take_update_task() else {
            return;
        };
        // The task ends when the channel closes, after `authorizationStateClosed`.
        if glib::future_with_timeout(CLOSE_TIMEOUT, task)
            .await
            .is_err()
        {
            tracing::warn!(account, "timeout while it waits for the client to close");
        }
    }
}
