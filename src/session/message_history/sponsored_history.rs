// SPDX-License-Identifier: GPL-3.0-or-later

//! Connects the history to its `SponsoredAds`.
//!
//! Do not add code that hides, filters, or delays them (D-027).

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use telegraph_core::{Client, Runtime, SponsoredMessages};

use super::{MessageHistory, imp};
use crate::session::{ChatType, Message};

impl MessageHistory {
    /// Requests the sponsored messages of a channel. Call it when a view shows the end
    /// of the chat. One open of the chat sends one request.
    pub fn load_sponsored(&self, client: Client) {
        if self.chat().chat_type() != ChatType::Channel || self.has_newer() || self.n_items() == 0 {
            return;
        }
        let Some(open_count) = self.imp().sponsored.borrow_mut().begin_request() else {
            return;
        };
        let chat_id = self.chat().id();
        let history = self.downgrade();
        glib::spawn_future_local(async move {
            let answer = request_sponsored(client, chat_id).await;
            if let Some(history) = history.upgrade() {
                history.apply_sponsored(open_count, answer);
            }
        });
    }

    /// Lets a failed request go again, for example when the connection returns.
    pub fn retry_sponsored(&self) {
        self.imp().sponsored.borrow_mut().retry();
    }

    /// Calls `handler` when sponsored messages arrive.
    pub fn connect_sponsored_loaded(&self, handler: impl Fn(&Self) + 'static) {
        self.connect_closure(
            imp::SPONSORED_LOADED,
            false,
            glib::closure_local!(move |history: &Self| handler(history)),
        );
    }

    /// Tells `TDLib` one time that the user saw a sponsored message.
    pub fn view_sponsored(&self, message_id: i64) {
        // The borrow ends before the request.
        let is_first_view = self.imp().sponsored.borrow_mut().mark_viewed(message_id);
        if is_first_view {
            tracing::debug!(request = "viewMessages", "sponsored message");
            self.view_messages([message_id]);
        }
    }

    /// Removes the sponsored messages. Use it only when the server says that it hid
    /// them for the user.
    pub fn remove_sponsored_hidden_by_server(&self) {
        self.imp().sponsored.borrow_mut().remove_hidden_by_server();
        self.place_sponsored();
    }

    /// Forgets the sponsored messages. The next open of the chat asks again.
    pub(super) fn forget_sponsored(&self) {
        self.imp().sponsored.borrow_mut().clear();
        self.place_sponsored();
    }

    pub(super) fn apply_sponsored(&self, open_count: u32, answer: Option<SponsoredMessages>) {
        let newest_id = self.imp().window.borrow().newest_id();
        let has_messages = self
            .imp()
            .sponsored
            .borrow_mut()
            .finish_request(open_count, answer, newest_id);
        if has_messages {
            self.place_sponsored();
            self.emit_by_name::<()>(imp::SPONSORED_LOADED, &[]);
        }
    }

    /// Gives each sponsored message to the message above it.
    pub(super) fn place_sponsored(&self) {
        let ads = &self.imp().sponsored;
        if ads.borrow().is_idle() {
            return;
        }
        let loaded: Vec<Message> = self.iter::<Message>().flatten().collect();
        // The borrow ends before the handlers of `notify` run.
        let placements = ads.borrow_mut().place(&loaded, self.has_newer());
        for (message, ad) in placements {
            message.set_sponsored(ad);
        }
    }
}

/// Requests the sponsored messages on the runtime. `None` if the request fails.
async fn request_sponsored(client: Client, chat_id: i64) -> Option<SponsoredMessages> {
    tracing::debug!(request = "getChatSponsoredMessages", "sponsored messages");
    let request = async move { client.sponsored_messages(chat_id).await };
    match Runtime::global().spawn(request).await {
        Ok(Ok(messages)) => Some(messages),
        Ok(Err(error)) => {
            tracing::warn!("cannot load the sponsored messages: {error}");
            None
        }
        Err(error) => {
            tracing::warn!("sponsored messages task failed: {error}");
            None
        }
    }
}
