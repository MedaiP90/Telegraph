// SPDX-License-Identifier: GPL-3.0-or-later

//! The drafts of the composer: save the unsent text of a chat, and load it again.

use std::cell::RefCell;
use std::time::Duration;

use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::glib;
use gtk::prelude::*;
use telegraph_core::{ComposerDocument, Draft, ReplyTarget, Runtime};

use super::imp::TelegraphComposer;
use super::mode::ComposerMode;
use super::replying::reply_header;
use crate::session::Chat;
use crate::ui::request::run_on_runtime;

/// The user stopped to write after this time.
const SAVE_DELAY: Duration = Duration::from_secs(2);

/// What the composer remembers to keep the draft of its chat up to date.
#[derive(Debug, Default)]
pub(super) struct DraftSync {
    /// The draft that the input and the chat agreed on last.
    synced: RefCell<Option<Draft>>,
    /// Runs the next save.
    timer: RefCell<Option<glib::SourceId>>,
}

impl DraftSync {
    /// Runs `save` after the delay. A new call starts the delay again.
    fn schedule(&self, save: impl FnOnce() + 'static) {
        self.cancel();
        let timer = glib::timeout_add_local_once(SAVE_DELAY, save);
        self.timer.replace(Some(timer));
    }

    fn cancel(&self) {
        if let Some(timer) = self.timer.take() {
            timer.remove();
        }
    }

    /// Forgets the timer that runs now. A removal of an ended source panics.
    fn expire(&self) {
        self.timer.take();
    }

    fn is_synced(&self, draft: Option<&Draft>) -> bool {
        self.synced.borrow().as_ref() == draft
    }

    fn set_synced(&self, draft: Option<Draft>) {
        self.synced.replace(draft);
    }
}

/// The facts that decide if a draft of another device can replace the input.
#[derive(Clone, Copy, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts about the input"
)]
struct InputState {
    is_open: bool,
    is_focused: bool,
    is_empty: bool,
    is_editing: bool,
}

impl InputState {
    fn accepts_remote_draft(self) -> bool {
        !self.is_open || (self.is_empty && !self.is_focused && !self.is_editing)
    }
}

impl TelegraphComposer {
    /// Saves the draft after the user stops to write.
    pub(super) fn schedule_draft_save(&self) {
        let composer = self.obj().downgrade();
        self.drafts.schedule(move || {
            if let Some(composer) = composer.upgrade() {
                let imp = composer.imp();
                imp.drafts.expire();
                imp.save_draft();
            }
        });
    }

    fn current_draft(&self) -> Option<Draft> {
        let reply = self.mode.borrow().reply().cloned();
        Draft::from_input(self.input.document(), reply)
    }

    /// Saves the input as the draft of the chat, if the user changed it. The edit mode
    /// has the text of an old message, which is not a draft.
    pub(super) fn save_draft(&self) {
        self.drafts.cancel();
        let Some((session, chat)) = self.bound() else {
            return;
        };
        if self.is_editing() {
            return;
        }
        let draft = self.current_draft();
        if self.drafts.is_synced(draft.as_ref()) {
            return;
        }
        self.drafts.set_synced(draft.clone());
        // The chat must have the draft before `TDLib` answers: the user can come back first.
        chat.change(|data| data.draft.clone_from(&draft));
        let (client, chat_id) = (session.client(), chat.id());
        Runtime::global().spawn(async move {
            if let Err(error) = client.set_draft(chat_id, draft.as_ref()).await {
                tracing::warn!("cannot save the draft: {error}");
            }
        });
    }

    /// Removes the draft of a sent message. `TDLib` removes its own copy when it sends.
    pub(super) fn forget_draft(&self, chat: &Chat) {
        self.drafts.cancel();
        self.drafts.set_synced(None);
        chat.change(|data| data.draft = None);
    }

    /// Puts a draft in the input, with the cursor at its end. `None` empties the input.
    pub(super) fn load_draft(&self, draft: Option<Draft>) {
        let Draft { document, reply } = draft.unwrap_or_default();
        self.mode.borrow_mut().take_reply();
        if let Some(reply) = &reply {
            self.mode.borrow_mut().start_reply(reply.clone());
            // The title stays until the answered message arrives.
            self.reply_header
                .replace((gettext("Loading…"), String::new()));
        }
        self.set_document_silently(&document);
        // The text handler is blocked, so the preview needs its own call.
        self.schedule_preview();
        self.refresh_mode();
        self.drafts.set_synced(self.current_draft());
        if let Some(reply) = reply {
            self.load_reply_header(reply);
        }
    }

    /// Replaces the input without a typing status and without a save: the user does not
    /// write this text.
    fn set_document_silently(&self, document: &ComposerDocument) {
        let handler = self
            .text_handler
            .get()
            .expect("internal error: constructed connects the handler");
        let buffer = self.input.buffer();
        buffer.block_signal(handler);
        self.input.set_document(document);
        buffer.unblock_signal(handler);
    }

    /// Applies a draft of another device, if it does not overwrite what the user does.
    pub(super) fn on_remote_draft(&self, chat: &Chat) {
        let draft = chat.draft_content();
        if self.drafts.is_synced(draft.as_ref()) {
            return;
        }
        let is_window_active = self
            .obj()
            .root()
            .and_downcast::<gtk::Window>()
            .is_some_and(|window| window.is_active());
        // A reply without text is also an input of the user.
        let is_empty = !self.has_text() && self.mode.borrow().mode() == ComposerMode::Normal;
        let state = InputState {
            is_open: self.shows_chat(chat.id()),
            is_focused: self.input.is_focus() && is_window_active,
            is_empty,
            is_editing: self.is_editing(),
        };
        if state.accepts_remote_draft() {
            self.load_draft(draft);
        }
    }

    fn load_reply_header(&self, reply: ReplyTarget) {
        let Some((session, chat)) = self.bound() else {
            return;
        };
        let (client, chat_id) = (session.client(), chat.id());
        let composer = self.obj().downgrade();
        glib::spawn_future_local(async move {
            let message_id = reply.message_id;
            let request = async move { client.message(chat_id, message_id).await };
            let result = run_on_runtime(request).await;
            let Some(composer) = composer.upgrade() else {
                return;
            };
            let imp = composer.imp();
            // The user can leave the chat or choose another reply while the request runs.
            let is_current =
                imp.shows_chat(chat_id) && imp.mode.borrow().replying_to() == Some(message_id);
            if !is_current {
                return;
            }
            match result {
                Ok(data) => {
                    let sender = session.peer(data.sender);
                    let header = reply_header(&data, sender, reply.quote.as_ref());
                    imp.reply_header.replace(header);
                }
                // The message is gone: the text is not an answer now.
                Err(_) => {
                    imp.mode.borrow_mut().take_reply();
                }
            }
            imp.refresh_mode();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An open chat with an input that the user does not use.
    const IDLE: InputState = InputState {
        is_open: true,
        is_focused: false,
        is_empty: true,
        is_editing: false,
    };

    #[test]
    fn a_closed_chat_takes_every_remote_draft() {
        let busy = InputState {
            is_open: false,
            is_focused: true,
            is_empty: false,
            is_editing: true,
        };
        assert!(busy.accepts_remote_draft());
    }

    #[test]
    fn an_open_chat_takes_a_remote_draft_only_when_the_input_is_idle() {
        assert!(IDLE.accepts_remote_draft());
        let focused = InputState {
            is_focused: true,
            ..IDLE
        };
        let written = InputState {
            is_empty: false,
            ..IDLE
        };
        let editing = InputState {
            is_editing: true,
            ..IDLE
        };
        for state in [focused, written, editing] {
            assert!(!state.accepts_remote_draft(), "{state:?}");
        }
    }
}
