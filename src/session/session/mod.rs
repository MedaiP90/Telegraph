// SPDX-License-Identifier: GPL-3.0-or-later

//! The `Session` type: one Telegram account and its `TDLib` client.

mod imp;
mod info_store;

use std::time::Duration;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, gio, glib};
use telegraph_core::{
    AuthorizationState as AuthorizationData, ChatListId, Client, CodeInfo, MessageSender, Runtime,
};

use super::{Chat, ChatListModel, MessageHistory, TelegraphFile, User};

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

    /// Returns the `User` or `Chat` of a message sender, if `TDLib` sent it.
    pub fn peer(&self, sender: MessageSender) -> Option<glib::Object> {
        match sender {
            MessageSender::User(id) => self.user(id).map(Cast::upcast),
            MessageSender::Chat(id) => self.chat(id).map(Cast::upcast),
        }
    }

    /// Returns the message history of a chat. `None` if `TDLib` did not send the chat.
    ///
    /// Views of the same chat get the same object. The history closes when the last
    /// view drops it.
    pub fn message_history(&self, chat_id: i64) -> Option<MessageHistory> {
        let chat = self.chat(chat_id)?;
        let session = self.downgrade();
        let history = self.imp().histories.open(chat_id, || {
            MessageHistory::new(chat, move |sender| session.upgrade()?.sender_object(sender))
        });
        Some(history)
    }

    /// Loads the member count of a group or channel into its object.
    pub fn load_full_info(&self, chat: &Chat) {
        let client = self.client();
        let kind = chat.kind();
        Runtime::global().spawn(async move {
            if let Err(error) = client.load_full_info(kind).await {
                tracing::warn!("cannot load the full information: {error}");
            }
        });
    }

    /// Returns the `User` or `Chat` of a message sender.
    fn sender_object(&self, sender: MessageSender) -> Option<glib::Object> {
        match sender {
            MessageSender::User(id) => Some(self.user_or_placeholder(id).upcast()),
            MessageSender::Chat(id) => self.chat(id).map(Cast::upcast),
        }
    }

    /// Returns the sorted model of a chat list. Each call gives the same object.
    pub fn chat_list(&self, id: ChatListId) -> ChatListModel {
        self.imp().chats.list(id)
    }

    /// Returns the `ChatFolder` items of the account, with the Main list at its place.
    /// Each call gives the same object. It is empty until `TDLib` sends the folders.
    pub fn chat_folders(&self) -> gio::ListStore {
        self.imp().chats.folders()
    }

    /// Returns the user ID of the account. 0 until `TDLib` sends it.
    pub fn my_id(&self) -> i64 {
        self.imp().info.my_id()
    }

    /// Returns the ID of the chat that has the replies to the account. 0 until `TDLib` sends it.
    pub fn replies_chat_id(&self) -> i64 {
        self.imp().info.replies_chat_id()
    }

    /// Returns the file with the ID. Each call gives the same object.
    pub fn file(&self, id: i32) -> TelegraphFile {
        self.imp().file(id)
    }

    /// Returns the image of the file, if it is already decoded.
    pub fn cached_texture(&self, file_id: i32) -> Option<gdk::Texture> {
        self.imp().textures.get(file_id)
    }

    /// Decodes the image of a downloaded file off the main thread. `None` if it cannot load.
    pub async fn load_texture(&self, file: &TelegraphFile) -> Option<gdk::Texture> {
        let path = file.local_path().into();
        self.imp().textures.load(file.id(), path).await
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
