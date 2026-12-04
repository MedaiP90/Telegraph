// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphComposer`.

use std::cell::{Cell, OnceCell, RefCell};
use std::sync::OnceLock;
use std::time::Instant;

use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::glib::subclass::Signal;
use gtk::prelude::*;
use gtk::{CompositeTemplate, glib};
use telegraph_core::{
    CanSend, ComposerDocument, NoSendReason, PreviewSettings, ReplyTarget, Runtime, TypingThrottle,
};

use super::drafts::DraftSync;
use super::link_preview::PreviewSync;
use super::mode::{ComposerMode, ModeState};
use super::replying::ReplyStep;
use crate::session::{Chat, Session};
use crate::ui::chat_row::FOREVER_SECONDS;
use crate::ui::composer_context_bar::TelegraphComposerContextBar;
use crate::ui::composer_input::TelegraphComposerInput;
use crate::ui::request::run_on_runtime;

/// The input grows to this number of lines, then it scrolls.
const MAX_INPUT_LINES: usize = 8;
const MESSAGE_SENT_SIGNAL: &str = "message-sent";
pub(super) const REPLY_PICKED_SIGNAL: &str = "reply-target-picked";

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/composer.ui")]
pub struct TelegraphComposer {
    #[template_child]
    stack: TemplateChild<gtk::Stack>,
    #[template_child]
    scrolled_window: TemplateChild<gtk::ScrolledWindow>,
    #[template_child]
    pub(super) input: TemplateChild<TelegraphComposerInput>,
    #[template_child]
    pub(super) context_bar: TemplateChild<TelegraphComposerContextBar>,
    #[template_child]
    pub(super) preview_bar: TemplateChild<TelegraphComposerContextBar>,
    #[template_child]
    send_button: TemplateChild<gtk::Button>,
    #[template_child]
    placeholder: TemplateChild<gtk::Label>,
    #[template_child]
    mute_button: TemplateChild<gtk::Button>,
    bound: RefCell<Option<(Session, Chat)>>,
    /// Handlers on the chat and on the user or group behind it.
    handlers: RefCell<Vec<(glib::Object, glib::SignalHandlerId)>>,
    typing: RefCell<TypingThrottle>,
    /// What the input is for: a new message, or a change of an old one.
    pub(super) mode: RefCell<ModeState>,
    /// Title and text of the context bar in the reply mode.
    pub(super) reply_header: RefCell<(String, String)>,
    /// A request of the edit mode runs.
    pub(super) is_saving: Cell<bool>,
    pub(super) drafts: DraftSync,
    pub(super) link_preview: PreviewSync,
    /// Handler of the text changes of the user. A draft load blocks it.
    pub(super) text_handler: OnceCell<glib::SignalHandlerId>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphComposer {
    const NAME: &'static str = "TelegraphComposer";
    type Type = super::TelegraphComposer;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        TelegraphComposerContextBar::ensure_type();
        TelegraphComposerInput::ensure_type();
        klass.bind_template();
        klass.bind_template_callbacks();
        klass.install_action("composer.send", None, |composer, _, _| {
            composer.imp().send();
        });
        klass.install_action("composer.cancel", None, |composer, _, _| {
            composer.imp().cancel();
        });
        klass.install_action("composer.edit-last", None, |composer, _, _| {
            composer.imp().edit_last();
        });
        klass.install_action("composer.reply-older", None, |composer, _, _| {
            composer.imp().step_reply(ReplyStep::Older);
        });
        klass.install_action("composer.reply-newer", None, |composer, _, _| {
            composer.imp().step_reply(ReplyStep::Newer);
        });
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphComposer {
    fn signals() -> &'static [Signal] {
        static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
        SIGNALS.get_or_init(|| {
            vec![
                Signal::builder(MESSAGE_SENT_SIGNAL).build(),
                Signal::builder(REPLY_PICKED_SIGNAL)
                    .param_types([i64::static_type()])
                    .build(),
            ]
        })
    }

    fn constructed(&self) {
        self.parent_constructed();
        let composer = self.obj().downgrade();
        let handler = self.input.buffer().connect_changed(move |_| {
            if let Some(composer) = composer.upgrade() {
                composer.imp().on_text_changed();
            }
        });
        self.text_handler
            .set(handler)
            .expect("internal error: constructed runs one time");
        self.add_preview_actions();
        self.refresh_mode();
    }

    fn dispose(&self) {
        self.send_typing(false);
        // The chat lives longer than the widget.
        self.unwatch();
        self.save_draft();
        // A second dispose must not read the input that is gone.
        self.bound.take();
    }
}

impl WidgetImpl for TelegraphComposer {
    /// The height of a line depends on the font settings, which are known here.
    fn map(&self) {
        let lines = "\n".repeat(MAX_INPUT_LINES - 1);
        let (_, text_height) = self.input.create_pango_layout(Some(&lines)).pixel_size();
        let margins = self.input.top_margin() + self.input.bottom_margin();
        self.scrolled_window
            .set_max_content_height(text_height + margins);
        self.parent_map();
    }
}
impl BinImpl for TelegraphComposer {}

#[gtk::template_callbacks]
impl TelegraphComposer {
    pub(super) fn set_chat(&self, chat: Option<(&Session, &Chat)>) {
        // The old chat is still bound here.
        self.send_typing(false);
        self.unwatch();
        self.save_draft();
        self.bound
            .replace(chat.map(|(session, chat)| (session.clone(), chat.clone())));
        self.typing.take();
        self.mode.take();
        self.is_saving.set(false);
        self.reset_preview();
        // Also empties the input if there is no chat or no draft.
        self.load_draft(chat.and_then(|(_, chat)| chat.draft_content()));
        if let Some((_, chat)) = chat {
            self.watch(chat);
            self.refresh();
        }
    }

    fn watch(&self, chat: &Chat) {
        let mut handlers: Vec<_> = [chat.clone().upcast::<glib::Object>(), chat.related_object()]
            .into_iter()
            .map(|object| {
                let composer = self.obj().downgrade();
                let handler = object.connect_notify_local(None, move |_, _| {
                    if let Some(composer) = composer.upgrade() {
                        composer.imp().refresh();
                    }
                });
                (object, handler)
            })
            .collect();
        let composer = self.obj().downgrade();
        let draft_handler = chat.connect_notify_local(Some("draft"), move |chat, _| {
            if let Some(composer) = composer.upgrade() {
                composer.imp().on_remote_draft(chat);
            }
        });
        handlers.push((chat.clone().upcast(), draft_handler));
        self.handlers.replace(handlers);
    }

    fn unwatch(&self) {
        for (object, handler) in self.handlers.take() {
            object.disconnect(handler);
        }
    }

    pub(super) fn bound(&self) -> Option<(Session, Chat)> {
        self.bound.borrow().clone()
    }

    /// Shows the input or the bar that tells why the account cannot write.
    pub(super) fn refresh(&self) {
        let Some((_, chat)) = self.bound() else {
            return;
        };
        // The account can change an old message also where it cannot send.
        let can_send = if self.is_editing() {
            CanSend::Yes
        } else {
            chat.can_send()
        };
        let page = match can_send {
            CanSend::Yes => "input",
            CanSend::No(NoSendReason::Forbidden) => "forbidden",
            CanSend::No(NoSendReason::ChannelReader) => "mute",
            CanSend::No(NoSendReason::NotJoined) => "join",
        };
        self.stack.set_visible_child_name(page);
        self.mute_button.set_label(&if chat.is_muted() {
            gettext("Un_mute")
        } else {
            gettext("_Mute")
        });
    }

    pub(super) fn is_editing(&self) -> bool {
        self.mode.borrow().editing().is_some()
    }

    /// Shows the context bar and the button of the current mode.
    pub(super) fn refresh_mode(&self) {
        let mode = self.mode.borrow().mode();
        self.context_bar.set_visible(mode != ComposerMode::Normal);
        // The edit mode sets its own texts when it starts.
        if mode == ComposerMode::Reply {
            let (title, preview) = &*self.reply_header.borrow();
            self.context_bar.show(title, preview);
        }
        let (icon, tooltip) = if mode == ComposerMode::Edit {
            ("object-select-symbolic", gettext("Save"))
        } else {
            ("go-up-symbolic", gettext("Send Message"))
        };
        self.refresh_preview_bar();
        self.send_button.set_icon_name(icon);
        self.send_button.set_tooltip_text(Some(&tooltip));
        // A disabled action lets the Escape key go on.
        self.obj()
            .action_set_enabled("composer.cancel", mode != ComposerMode::Normal);
        self.refresh_input_state();
    }

    pub(super) fn has_text(&self) -> bool {
        !self.input.text().trim().is_empty()
    }

    /// Shows the placeholder and enables the send button, as the input requires.
    pub(super) fn refresh_input_state(&self) {
        self.placeholder
            .set_visible(self.input.buffer().char_count() == 0);
        // An empty edit is a request to delete the message.
        let can_submit = if self.is_editing() {
            !self.is_saving.get()
        } else {
            self.has_text()
        };
        self.obj().action_set_enabled("composer.send", can_submit);
    }

    fn on_text_changed(&self) {
        self.refresh_input_state();
        // The other people do not see that the account changes an old message.
        self.send_typing(self.has_text() && !self.is_editing());
        self.schedule_draft_save();
        self.schedule_preview();
    }

    /// Tells the chat that the user writes or stopped, if it is time to do so.
    pub(super) fn send_typing(&self, has_text: bool) {
        let Some((session, chat)) = self.bound() else {
            return;
        };
        let Some(signal) = self
            .typing
            .borrow_mut()
            .input_changed(has_text, Instant::now())
        else {
            return;
        };
        let (client, chat_id) = (session.client(), chat.id());
        Runtime::global().spawn(async move {
            if let Err(error) = client.send_typing(chat_id, signal).await {
                tracing::debug!("cannot send the typing status: {error}");
            }
        });
    }

    fn send(&self) {
        if self.is_editing() {
            self.save();
            return;
        }
        let Some((session, chat)) = self.bound() else {
            return;
        };
        if !self.has_text() || chat.can_send() != CanSend::Yes {
            return;
        }
        let document = self.input.document();
        let reply = self.mode.borrow_mut().take_reply();
        let preview = self.preview_settings(&chat);
        self.reset_preview();
        let (client, chat_id) = (session.client(), chat.id());
        let composer = self.obj().downgrade();
        glib::spawn_future_local(async move {
            let (sent, sent_reply) = (document.clone(), reply.clone());
            let sent_preview = preview.clone();
            let request = async move {
                client
                    .send_text(chat_id, &sent, sent_reply, &sent_preview)
                    .await
            };
            if let Err(failure) = run_on_runtime(request).await
                && let Some(composer) = composer.upgrade()
            {
                composer.imp().restore(chat_id, &document, reply, preview);
                composer.imp().show_toast(&failure.message);
            }
        });
        self.input.set_text("");
        self.refresh_mode();
        self.forget_draft(&chat);
        self.obj().emit_by_name::<()>(MESSAGE_SENT_SIGNAL, &[]);
    }

    /// Gives back a rejected message, if the user did not write more.
    fn restore(
        &self,
        chat_id: i64,
        document: &ComposerDocument,
        reply: Option<ReplyTarget>,
        preview: PreviewSettings,
    ) {
        if !self.shows_chat(chat_id) || self.input.buffer().char_count() != 0 {
            return;
        }
        // The user can start another reply while the request runs.
        let is_replying = self.mode.borrow().replying_to().is_some();
        if let Some(reply) = reply.filter(|_| !is_replying) {
            self.mode.borrow_mut().start_reply(reply);
            self.refresh_mode();
        }
        self.restore_preview(preview);
        self.input.set_document(document);
    }

    pub(super) fn show_toast(&self, message: &str) {
        // Only the chat page can show a toast.
        let _ = WidgetExt::activate_action(
            &*self.obj(),
            "chat.show-toast",
            Some(&message.to_variant()),
        );
    }

    #[template_callback]
    fn on_mute_clicked(&self) {
        let Some((session, chat)) = self.bound() else {
            return;
        };
        let seconds = if chat.is_muted() { 0 } else { FOREVER_SECONDS };
        let (client, chat_id) = (session.client(), chat.id());
        self.run_command(async move { client.mute_chat(chat_id, seconds).await });
    }

    #[template_callback]
    fn on_join_clicked(&self) {
        let Some((session, chat)) = self.bound() else {
            return;
        };
        let (client, chat_id) = (session.client(), chat.id());
        self.run_command(async move { client.join_chat(chat_id).await });
    }

    /// Runs a request of a bar button. The bar changes when the updates arrive.
    fn run_command(
        &self,
        request: impl Future<Output = telegraph_core::Result<()>> + Send + 'static,
    ) {
        let composer = self.obj().downgrade();
        glib::spawn_future_local(async move {
            if let Err(failure) = run_on_runtime(request).await
                && let Some(composer) = composer.upgrade()
            {
                composer.imp().show_toast(&failure.message);
            }
        });
    }
}
