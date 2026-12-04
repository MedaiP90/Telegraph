// SPDX-License-Identifier: GPL-3.0-or-later

//! The loaded part of the history of one chat, and the updates that change it.

mod imp;
mod open_state;
mod read_batch;
mod replies;
mod sponsored_ads;
mod sponsored_history;
mod store;
#[cfg(test)]
mod tests;
mod window;

use std::iter;
use std::ops::Range;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};
use telegraph_core::{
    Client, HISTORY_PAGE_LIMIT, HistoryPage, HistoryRange, LayoutContext, MessageChange,
    MessageData, MessageSender, Runtime,
};

use super::{Chat, Message};
use imp::{Loading, SenderResolver};
use read_batch::BATCH_DELAY;
pub use store::HistoryStore;

glib::wrapper! {
    /// A `gio::ListModel` of the loaded `Message` objects of one chat, the oldest first.
    ///
    /// It holds a window of the history. The window can grow at both ends.
    pub struct MessageHistory(ObjectSubclass<imp::MessageHistory>)
        @implements gio::ListModel;
}

impl MessageHistory {
    /// Creates the empty history of a chat. `resolve_sender` gives the sender objects.
    pub fn new(
        chat: Chat,
        resolve_sender: impl Fn(MessageSender) -> Option<glib::Object> + 'static,
    ) -> Self {
        let history: Self = glib::Object::new();
        let imp = history.imp();
        let unread_from_id = if chat.unread_count() > 0 {
            chat.last_read_inbox_id() + 1
        } else {
            0
        };
        imp.unread_from_id.set(unread_from_id);
        imp.has_older.set(true);
        imp.chat
            .set(chat)
            .expect("internal error: a new history has no chat");
        imp.resolve_sender
            .set(SenderResolver(Box::new(resolve_sender)))
            .expect("internal error: a new history has no resolver");
        history
    }

    /// Tells `TDLib` that a view shows the chat. Call it when the page shows.
    pub fn open_chat(&self, client: Client) {
        self.imp().open_state.open(client, self.chat().id());
    }

    /// Tells `TDLib` that no view shows the chat. Call it when the page hides.
    pub fn close_chat(&self) {
        let viewed_ids = self.imp().read_batch.borrow_mut().take();
        self.imp().open_state.close(self.chat().id(), viewed_ids);
        self.forget_sponsored();
    }

    /// Marks messages that the user sees as read. One request goes for many calls.
    pub fn view_messages(&self, ids: impl IntoIterator<Item = i64>) {
        if !self.imp().read_batch.borrow_mut().add(ids) {
            return;
        }
        let history = self.downgrade();
        glib::timeout_add_local_once(BATCH_DELAY, move || {
            if let Some(history) = history.upgrade() {
                let ids = history.imp().read_batch.borrow_mut().take();
                // `close_chat` can take the batch before the delay ends.
                if !ids.is_empty() {
                    history.imp().open_state.view(history.chat().id(), ids);
                }
            }
        });
    }

    /// Replaces the window with the last page of the chat.
    pub fn open_at_end(&self, client: Client) {
        self.reset();
        self.load(client, HistoryPage::Older);
    }

    /// Replaces the window with the messages around the message.
    pub fn open_at(&self, client: Client, message_id: i64) {
        self.reset();
        self.set_has_newer(true);
        self.load(client, HistoryPage::Around(message_id));
    }

    /// Returns the position of a loaded message. For a message outside the window, it
    /// loads the messages around it and returns `None`.
    pub fn jump_to(&self, client: Client, message_id: i64) -> Option<u32> {
        let position = self.position_of(message_id);
        if position.is_none() {
            self.open_at(client, message_id);
        }
        position
    }

    /// Returns the position of a loaded message.
    pub fn position_of(&self, message_id: i64) -> Option<u32> {
        self.position(message_id).map(model_index)
    }

    /// Returns the message that the unread separator is above, if it is loaded.
    pub fn first_unread_id(&self) -> Option<i64> {
        self.imp().window.borrow().first_unread_id()
    }

    /// Calls `handler` when a page ends: complete, empty, or failed.
    pub fn connect_load_finished(&self, handler: impl Fn(&Self) + 'static) {
        self.connect_closure(
            imp::LOAD_FINISHED,
            false,
            glib::closure_local!(move |history: &Self| handler(history)),
        );
    }

    /// Calls `handler` with the ID of each message that is deleted for good.
    pub fn connect_message_deleted(&self, handler: impl Fn(i64) + 'static) {
        self.connect_closure(
            imp::MESSAGE_DELETED,
            false,
            glib::closure_local!(move |_: &Self, id: i64| handler(id)),
        );
    }

    /// Loads the page before the window. It does nothing while a page loads.
    pub fn load_older(&self, client: Client) {
        if self.has_older() {
            self.load(client, HistoryPage::Older);
        }
    }

    /// Loads the page after the window. It does nothing while a page loads.
    pub fn load_newer(&self, client: Client) {
        if self.has_newer() && self.n_items() > 0 {
            self.load(client, HistoryPage::Newer);
        }
    }

    /// Applies a change that `TDLib` reports for a message of the chat.
    pub fn apply_change(&self, change: MessageChange) {
        match change {
            MessageChange::New(message) => self.add_new(*message),
            MessageChange::Sent { old_id, message } => self.replace_id(old_id, *message),
            MessageChange::Content { id, content } => {
                self.edit_replied_content(id, &content);
                self.edit(id, |message| message.content = content);
            }
            MessageChange::Edited { id, edit_date } => {
                self.edit(id, |message| message.edit_date = edit_date);
            }
            MessageChange::InteractionInfo { id, info } => {
                self.edit(id, |message| message.interaction_info = info);
            }
            MessageChange::Pinned { id, is_pinned } => {
                self.edit(id, |message| message.is_pinned = is_pinned);
            }
            MessageChange::Deleted { ids } => self.delete(&ids),
            MessageChange::MentionRead { id } => {
                self.edit(id, |message| message.contains_unread_mention = false);
            }
            MessageChange::UnreadReactions { id, count } => {
                self.edit(id, |message| message.unread_reaction_count = count);
            }
        }
    }

    /// Empties the window. The answer of a page that loads now is dropped.
    fn reset(&self) {
        let imp = self.imp();
        imp.generation.set(imp.generation.get().wrapping_add(1));
        imp.loading.take();
        let removed = imp.window.take();
        if removed.len() > 0 {
            self.items_changed(0, model_index(removed.len()), 0);
        }
        self.set_has_older(true);
        self.set_has_newer(false);
    }

    /// Requests the page until it is full or a request adds no message.
    fn load(&self, client: Client, page: HistoryPage) {
        if !self.begin_load() {
            return;
        }
        let chat_id = self.chat().id();
        let generation = self.imp().generation.get();
        // The task holds a weak reference: it must not keep the history alive.
        let history = self.downgrade();
        glib::spawn_future_local(async move {
            let current = || {
                history
                    .upgrade()
                    .filter(|history| history.imp().generation.get() == generation)
            };
            while let Some(range) = current().map(|history| history.range(page)) {
                let messages = request_history(client.clone(), chat_id, range).await;
                let Some(history) = current() else {
                    return;
                };
                let needs_more =
                    messages.is_some_and(|messages| history.apply_page(page, messages));
                if !needs_more {
                    history.finish_load();
                    return;
                }
            }
        });
    }

    /// Returns `false` if a page already loads.
    fn begin_load(&self) -> bool {
        let mut loading = self.imp().loading.borrow_mut();
        if loading.is_some() {
            return false;
        }
        *loading = Some(Loading::default());
        true
    }

    fn finish_load(&self) {
        self.imp().loading.take();
        self.emit_by_name::<()>(imp::LOAD_FINISHED, &[]);
    }

    fn range(&self, page: HistoryPage) -> HistoryRange {
        let window = self.imp().window.borrow();
        page.range(window.oldest_id(), window.newest_id())
    }

    /// Merges one answer of a page. Returns `true` if the page needs one more request.
    fn apply_page(&self, page: HistoryPage, mut messages: Vec<MessageData>) -> bool {
        if let Some(loading) = &*self.imp().loading.borrow() {
            messages.retain(|message| !loading.deleted.contains(&message.id));
        }
        let added = self.merge(messages);
        let total = self
            .imp()
            .loading
            .borrow_mut()
            .as_mut()
            .map_or(0, |loading| {
                loading.added += added;
                loading.added
            });
        if added == 0 {
            match page {
                HistoryPage::Older => self.set_has_older(false),
                HistoryPage::Newer => self.reach_end(),
                HistoryPage::Around(_) => {}
            }
            return false;
        }
        if page != HistoryPage::Older && self.has_last_message() {
            self.reach_end();
            if page == HistoryPage::Newer {
                return false;
            }
        }
        total < HISTORY_PAGE_LIMIT
    }

    fn has_last_message(&self) -> bool {
        let newest = self.imp().window.borrow().newest_id();
        self.chat()
            .last_message()
            .is_some_and(|last| newest >= last.0.id)
    }

    /// The window reaches the newest message: add the messages that arrived meanwhile.
    fn reach_end(&self) {
        let arrived = self
            .imp()
            .loading
            .borrow_mut()
            .as_mut()
            .map_or_else(Vec::new, |loading| std::mem::take(&mut loading.arrived));
        self.set_has_newer(false);
        self.merge(arrived);
    }

    /// Inserts the messages that the window does not have. Returns their number.
    ///
    /// It only inserts, so the view keeps its scroll position (D-024). A message that
    /// the window has stays as it is: an update can be newer than the answer.
    fn merge(&self, mut messages: Vec<MessageData>) -> usize {
        messages.retain(|message| self.position(message.id).is_none());
        messages.sort_unstable_by_key(|message| message.id);
        messages.dedup_by_key(|message| message.id);
        let added = messages.len();
        let mut rest = messages.into_iter().peekable();
        // Each turn inserts the messages that go before the same loaded message.
        while let Some(first_id) = rest.peek().map(|message| message.id) {
            let (position, next_id) = self.imp().window.borrow().insertion_point(first_id);
            let run = iter::from_fn(|| rest.next_if(|message| message.id < next_id))
                .map(|data| self.create_message(data))
                .collect();
            self.insert(position, run);
        }
        added
    }

    fn create_message(&self, data: MessageData) -> Message {
        let sender = self.sender_object(data.sender);
        Message::new(data, sender)
    }

    fn sender_object(&self, sender: MessageSender) -> Option<glib::Object> {
        self.imp()
            .resolve_sender
            .get()
            .and_then(|resolver| (resolver.0)(sender))
    }

    fn insert(&self, position: usize, run: Vec<Message>) {
        let count = run.len();
        self.imp().window.borrow_mut().insert(position, run);
        self.update_layout(position..position + count + 1);
        self.items_changed(model_index(position), 0, model_index(count));
        self.place_sponsored();
    }

    fn remove(&self, position: usize) -> Message {
        let message = self.imp().window.borrow_mut().remove(position);
        self.update_layout(position..position + 1);
        self.items_changed(model_index(position), 1, 0);
        // The row that goes loses its sponsored message: the object can come back.
        message.set_sponsored(None);
        self.place_sponsored();
        message
    }

    /// Computes the separators and group places of the rows again.
    fn update_layout(&self, rows: Range<usize>) {
        let context = LayoutContext {
            unread_from_id: self.imp().unread_from_id.get(),
            has_older: self.has_older(),
        };
        let layouts = self.imp().window.borrow().layouts(rows, context);
        // The handlers of `notify` run after the borrow ends.
        for (message, layout, group) in layouts {
            message.set_layout(layout);
            message.set_group(group);
        }
    }

    fn position(&self, id: i64) -> Option<usize> {
        self.imp().window.borrow().position(id)
    }

    /// Returns a loaded message.
    pub fn message(&self, id: i64) -> Option<Message> {
        self.imp().window.borrow().find(id)
    }

    /// Changes a loaded message. A message outside the window loads with its new data.
    fn edit(&self, id: i64, edit: impl FnOnce(&mut MessageData)) {
        if let Some(message) = self.message(id) {
            message.change(edit);
        }
    }

    /// Adds a new message of the chat, if the window reaches the end of the chat.
    fn add_new(&self, data: MessageData) {
        if let Some(message) = self.message(data.id) {
            message.change(|old| *old = data);
        } else if !self.has_newer() {
            self.merge(vec![data]);
        } else if let Some(loading) = self.imp().loading.borrow_mut().as_mut() {
            loading.arrived.push(data);
        }
    }

    /// Gives a sent or failed message its new ID. The row stays the same object.
    fn replace_id(&self, old_id: i64, data: MessageData) {
        let Some(position) = self.position(old_id) else {
            self.add_new(data);
            return;
        };
        let keeps_order = self.imp().window.borrow().keeps_order(position, data.id);
        if keeps_order {
            if let Some(message) = self.message(old_id) {
                message.change(|old| *old = data);
                self.update_layout(position..position + 2);
                self.place_sponsored();
            }
            return;
        }
        let message = self.remove(position);
        if let Some(existing) = self.message(data.id) {
            existing.change(|old| *old = data);
            return;
        }
        let (position, _) = self.imp().window.borrow().insertion_point(data.id);
        message.change(|old| *old = data);
        self.insert(position, vec![message]);
    }

    fn delete(&self, ids: &[i64]) {
        if let Some(loading) = self.imp().loading.borrow_mut().as_mut() {
            loading.deleted.extend(ids);
            loading.arrived.retain(|message| !ids.contains(&message.id));
        }
        for &id in ids {
            if let Some(position) = self.position(id) {
                self.remove(position);
            }
            self.emit_by_name::<()>(imp::MESSAGE_DELETED, &[&id]);
        }
        self.mark_replied_deleted(ids);
    }

    fn chat(&self) -> &Chat {
        self.imp()
            .chat
            .get()
            .expect("internal error: MessageHistory::new sets the chat")
    }

    fn set_has_older(&self, has_older: bool) {
        if self.imp().has_older.replace(has_older) != has_older {
            // The first row can now be a sure first unread message.
            self.update_layout(0..1);
            self.notify_has_older();
        }
    }

    fn set_has_newer(&self, has_newer: bool) {
        if self.imp().has_newer.replace(has_newer) != has_newer {
            self.place_sponsored();
            self.notify_has_newer();
        }
    }
}

/// Requests one range on the runtime. `None` if the request fails.
async fn request_history(
    client: Client,
    chat_id: i64,
    range: HistoryRange,
) -> Option<Vec<MessageData>> {
    let request = async move { client.chat_history(chat_id, range).await };
    match Runtime::global().spawn(request).await {
        Ok(Ok(messages)) => Some(messages),
        Ok(Err(error)) => {
            tracing::warn!("cannot load the history: {error}");
            None
        }
        Err(error) => {
            tracing::warn!("history task failed: {error}");
            None
        }
    }
}

/// Converts a window index to the index type of `gio::ListModel`.
fn model_index(index: usize) -> u32 {
    u32::try_from(index).expect("internal error: a history has fewer than u32::MAX messages")
}
