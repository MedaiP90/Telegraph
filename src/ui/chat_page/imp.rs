// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphChatPage`.

use std::cell::RefCell;

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, glib};
use telegraph_core::Client;

use super::message_actions;
use crate::session::{Chat, Message, Session};
use crate::ui::chat_header::TelegraphChatHeader;
use crate::ui::composer::TelegraphComposer;
use crate::ui::history_view::TelegraphHistoryView;
use crate::ui::selection_bar::{MessageSelection, TelegraphSelectionBar};

#[derive(CompositeTemplate, Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::TelegraphChatPage)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/chat_page.ui")]
pub struct TelegraphChatPage {
    #[template_child]
    header_bar: TemplateChild<adw::HeaderBar>,
    #[template_child]
    header: TemplateChild<TelegraphChatHeader>,
    #[template_child]
    selection_bar: TemplateChild<TelegraphSelectionBar>,
    #[template_child]
    menu_button: TemplateChild<gtk::MenuButton>,
    #[template_child]
    stack: TemplateChild<gtk::Stack>,
    #[template_child]
    toast_overlay: TemplateChild<adw::ToastOverlay>,
    #[template_child]
    history_view: TemplateChild<TelegraphHistoryView>,
    #[template_child]
    composer: TemplateChild<TelegraphComposer>,
    /// The chat that the page shows.
    #[property(get, set = Self::set_chat, nullable, explicit_notify)]
    chat: RefCell<Option<Chat>>,
    pub(super) session: RefCell<Option<Session>>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphChatPage {
    const NAME: &'static str = "TelegraphChatPage";
    type Type = super::TelegraphChatPage;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        TelegraphChatHeader::ensure_type();
        TelegraphComposer::ensure_type();
        TelegraphHistoryView::ensure_type();
        TelegraphSelectionBar::ensure_type();
        klass.bind_template();
        klass.bind_template_callbacks();
        klass.install_action(
            "chat.show-toast",
            Some(glib::VariantTy::STRING),
            |page, _, parameter| {
                if let Some(message) = parameter.and_then(glib::Variant::str) {
                    page.imp().show_toast(message);
                }
            },
        );
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for TelegraphChatPage {
    fn constructed(&self) {
        self.parent_constructed();
        let page = self.obj();
        message_actions::install(&page);
        let page = page.downgrade();
        self.message_selection().connect_changed(move |_| {
            if let Some(page) = page.upgrade() {
                page.imp().show_selection();
            }
        });
    }
}
impl WidgetImpl for TelegraphChatPage {}
impl BinImpl for TelegraphChatPage {}

#[gtk::template_callbacks]
impl TelegraphChatPage {
    #[template_callback]
    fn on_message_sent(&self) {
        self.history_view.jump_to_bottom();
    }

    #[template_callback]
    fn on_reply_target_picked(&self, message_id: i64) {
        self.history_view.show_reply_target(message_id);
    }

    pub(super) fn show_toast(&self, message: &str) {
        // A toast reads its title as markup.
        let toast = adw::Toast::builder()
            .title(message)
            .use_markup(false)
            .build();
        self.toast_overlay.add_toast(toast);
    }

    pub(super) fn edit_message(&self, message: &Message) {
        self.composer.edit(message);
    }

    pub(super) fn reply_to_message(&self, message: &Message) {
        let selection = self.history_view.selected_text(message.id());
        self.composer.reply(message, selection);
    }

    pub(super) fn message_selection(&self) -> MessageSelection {
        self.history_view.message_selection()
    }

    /// Returns a loaded message of the shown chat.
    pub(super) fn message(&self, id: i64) -> Option<Message> {
        let chat = self.chat.borrow().clone()?;
        let session = self.session.borrow().clone()?;
        session.message_history(chat.id())?.message(id)
    }

    pub(super) fn client(&self) -> Option<Client> {
        self.session.borrow().as_ref().map(Session::client)
    }

    /// The selection bar takes the place of the header bar in the selection mode.
    fn show_selection(&self) {
        let count = self.message_selection().len();
        self.selection_bar.set_count(count);
        self.selection_bar.set_visible(count > 0);
        self.header_bar.set_visible(count == 0);
    }

    fn set_chat(&self, chat: Option<Chat>) {
        if *self.chat.borrow() == chat {
            return;
        }
        self.chat.replace(chat);
        let chat = self.chat.borrow().clone();
        let session = self.session.borrow().clone();
        let shown = session.as_ref().zip(chat.as_ref());
        self.header.set_chat(shown);
        self.header_bar.set_show_title(shown.is_some());
        self.menu_button.set_visible(shown.is_some());
        self.stack
            .set_visible_child_name(if shown.is_some() { "history" } else { "empty" });
        self.history_view.set_chat(shown);
        self.composer.set_visible(shown.is_some());
        self.composer.set_chat(shown);
        if let Some((session, chat)) = shown {
            session.load_full_info(chat);
        }
        self.obj().notify_chat();
    }
}
