// SPDX-License-Identifier: GPL-3.0-or-later

//! The edit mode of the composer: start, save, delete, and cancel.

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::glib;
use telegraph_core::{ComposerDocument, Deletion, MessageContentData, Moderation, SendState};

use super::imp::TelegraphComposer;
use super::mode::SaveStep;
use crate::session::{Message, summary_text};
use crate::ui::confirm_dialog::{confirm_dialog, is_confirmed};
use crate::ui::delete_dialog::confirm_delete;
use crate::ui::request::run_on_runtime;

/// `Up` asks `TDLib` about this many of the last own messages, at most.
const MAX_EDIT_CANDIDATES: usize = 10;

impl TelegraphComposer {
    /// Starts to edit a text message. Asks first if it drops changes of another edit.
    pub(super) fn edit(&self, message: &Message) {
        if self.mode.borrow().editing() == Some(message.id()) {
            self.input.grab_focus();
            return;
        }
        let composer = self.obj().clone();
        let message = message.clone();
        glib::spawn_future_local(async move {
            let imp = composer.imp();
            let chat_id = message.chat_id();
            if imp.confirm_discard().await && imp.shows_chat(chat_id) {
                imp.load_for_edit(&message);
            }
        });
    }

    fn load_for_edit(&self, message: &Message) {
        let data = message.data();
        let MessageContentData::Text(text, _) = &data.content else {
            return;
        };
        // The edit mode saves no draft, so the new message must be safe before it starts.
        self.save_draft();
        let current = self.input.document();
        self.mode.borrow_mut().start_edit(data.id, current);
        self.input
            .set_document(&ComposerDocument::from_formatted_text(text));
        let loaded = self.input.document();
        self.mode.borrow_mut().set_original(loaded);
        self.context_bar.show(
            &gettext("Edit Message"),
            &summary_text(&data.content.summary(), data.is_outgoing),
        );
        self.is_saving.set(false);
        self.refresh();
        self.refresh_mode();
        self.focus_input();
    }

    /// A menu gives the focus back to the history when it closes, so this waits.
    pub(super) fn focus_input(&self) {
        let input = self.input.downgrade();
        glib::idle_add_local_once(move || {
            if let Some(input) = input.upgrade() {
                input.grab_focus();
            }
        });
    }

    /// Puts the previous text back.
    fn end_edit(&self) {
        let Some(previous) = self.mode.borrow_mut().finish_edit() else {
            return;
        };
        self.input.set_document(&previous);
        // The user does not write the text that comes back.
        self.send_typing(false);
        self.is_saving.set(false);
        self.refresh();
        self.refresh_mode();
    }

    /// Ends the edit, or the reply if there is no edit.
    pub(super) fn cancel(&self) {
        if !self.is_editing() {
            self.mode.borrow_mut().take_reply();
            self.refresh_mode();
            self.schedule_draft_save();
            return;
        }
        let composer = self.obj().clone();
        glib::spawn_future_local(async move {
            composer.imp().leave_edit().await;
        });
    }

    /// Leaves the edit mode, after a question if a change gets lost. Returns `false` if
    /// the user keeps the edit.
    pub(super) async fn leave_edit(&self) -> bool {
        let is_confirmed = self.confirm_discard().await;
        if is_confirmed {
            self.end_edit();
        }
        is_confirmed
    }

    /// Returns `true` if no change gets lost, or if the user agrees to lose it.
    async fn confirm_discard(&self) -> bool {
        let is_changed = self.mode.borrow().is_changed(&self.input.document());
        if !is_changed {
            return true;
        }
        let dialog = confirm_dialog(&gettext("Discard Changes?"), None, &gettext("_Discard"));
        is_confirmed(&dialog, &*self.obj()).await
    }

    pub(super) fn save(&self) {
        if self.is_saving.get() {
            return;
        }
        let document = self.input.document();
        let step = self.mode.borrow().save_step(&document);
        match step {
            SaveStep::Close => self.end_edit(),
            SaveStep::Delete => self.delete_edited(),
            SaveStep::Send => self.send_edit(document),
        }
    }

    /// Sends the new text. The edit mode stays until `TDLib` accepts it.
    fn send_edit(&self, document: ComposerDocument) {
        let (Some((session, chat)), Some(message_id)) =
            (self.bound(), self.mode.borrow().editing())
        else {
            return;
        };
        let (client, chat_id) = (session.client(), chat.id());
        let request = async move { client.edit_text(chat_id, message_id, &document).await };
        self.finish_after(chat_id, message_id, request);
    }

    /// Asks to delete the message of an edit that has no text.
    fn delete_edited(&self) {
        let (Some((session, chat)), Some(message_id)) =
            (self.bound(), self.mode.borrow().editing())
        else {
            return;
        };
        let (client, chat_id) = (session.client(), chat.id());
        self.set_saving(true);
        let composer = self.obj().clone();
        glib::spawn_future_local(async move {
            let imp = composer.imp();
            let request = {
                let client = client.clone();
                async move { client.delete_options(chat_id, &[message_id], None).await }
            };
            let options = match run_on_runtime(request).await {
                Ok(options) => options,
                Err(failure) => {
                    imp.show_toast(&failure.message);
                    None
                }
            };
            let choice = match options {
                Some(options) => confirm_delete(&composer, &chat, 1, options).await,
                None => None,
            };
            if !imp.is_editing_message(chat_id, message_id) {
                return;
            }
            let Some(choice) = choice else {
                imp.set_saving(false);
                return;
            };
            let deletion = Deletion {
                chat_id,
                message_ids: vec![message_id],
                revoke: choice.revoke,
                target: None,
                moderation: Moderation::default(),
            };
            let request = async move { client.delete_messages(deletion).await };
            imp.finish_after(chat_id, message_id, request);
        });
    }

    /// Runs the request, then leaves the edit mode of the message.
    fn finish_after(
        &self,
        chat_id: i64,
        message_id: i64,
        request: impl Future<Output = telegraph_core::Result<()>> + Send + 'static,
    ) {
        self.set_saving(true);
        let composer = self.obj().downgrade();
        glib::spawn_future_local(async move {
            let result = run_on_runtime(request).await;
            let Some(composer) = composer.upgrade() else {
                return;
            };
            let imp = composer.imp();
            // The user can edit another message now.
            let is_current = imp.is_editing_message(chat_id, message_id);
            match result {
                Ok(()) if is_current => imp.end_edit(),
                Ok(()) => {}
                Err(failure) => {
                    if is_current {
                        imp.set_saving(false);
                    }
                    imp.show_toast(&failure.message);
                }
            }
        });
    }

    fn set_saving(&self, is_saving: bool) {
        self.is_saving.set(is_saving);
        self.refresh_input_state();
    }

    pub(super) fn shows_chat(&self, chat_id: i64) -> bool {
        self.bound().is_some_and(|(_, chat)| chat.id() == chat_id)
    }

    fn is_editing_message(&self, chat_id: i64, message_id: i64) -> bool {
        self.shows_chat(chat_id) && self.mode.borrow().editing() == Some(message_id)
    }

    /// Edits the last loaded message of the account that `TDLib` lets it change.
    pub(super) fn edit_last(&self) {
        if self.is_editing() {
            return;
        }
        let Some((session, chat)) = self.bound() else {
            return;
        };
        let (client, chat_id) = (session.client(), chat.id());
        let Some(history) = session.message_history(chat_id) else {
            return;
        };
        let candidates: Vec<Message> = (0..history.n_items())
            .rev()
            .filter_map(|position| history.item(position).and_downcast::<Message>())
            .filter(is_own_text)
            .take(MAX_EDIT_CANDIDATES)
            .collect();
        let composer = self.obj().downgrade();
        glib::spawn_future_local(async move {
            for message in candidates {
                let client = client.clone();
                let message_id = message.id();
                let request = async move { client.message_properties(chat_id, message_id).await };
                let result = run_on_runtime(request).await;
                let Some(composer) = composer.upgrade() else {
                    return;
                };
                let imp = composer.imp();
                // The user can write or leave the chat while the request runs.
                let is_idle = imp.shows_chat(chat_id)
                    && !imp.is_editing()
                    && imp.input.buffer().char_count() == 0;
                if !is_idle {
                    return;
                }
                match result {
                    Ok(properties) if properties.can_be_edited => {
                        imp.load_for_edit(&message);
                        return;
                    }
                    Ok(_) => {}
                    Err(failure) => {
                        imp.show_toast(&failure.message);
                        return;
                    }
                }
            }
        });
    }
}

fn is_own_text(message: &Message) -> bool {
    let data = message.data();
    data.is_outgoing
        && data.send_state == SendState::Sent
        && matches!(data.content, MessageContentData::Text(..))
}
