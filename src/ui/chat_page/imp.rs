// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphChatPage`.

use std::cell::{Cell, RefCell};

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, gio, glib};

use crate::session::{Chat, Message, MessageHistory, Session};
use crate::ui::chat_header::TelegraphChatHeader;
use crate::ui::message_row::TelegraphMessageRow;

#[derive(CompositeTemplate, Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::TelegraphChatPage)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/chat_page.ui")]
pub struct TelegraphChatPage {
    #[template_child]
    header_bar: TemplateChild<adw::HeaderBar>,
    #[template_child]
    header: TemplateChild<TelegraphChatHeader>,
    #[template_child]
    menu_button: TemplateChild<gtk::MenuButton>,
    #[template_child]
    stack: TemplateChild<gtk::Stack>,
    #[template_child]
    toast_overlay: TemplateChild<adw::ToastOverlay>,
    #[template_child]
    list_view: TemplateChild<gtk::ListView>,
    #[template_child]
    selection: TemplateChild<gtk::NoSelection>,
    /// The chat that the page shows.
    #[property(get, set = Self::set_chat, nullable, explicit_notify)]
    chat: RefCell<Option<Chat>>,
    history: RefCell<Option<MessageHistory>>,
    /// The message to scroll to after the history loads it.
    jump_target: Cell<Option<i64>>,
    pub(super) session: RefCell<Option<Session>>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphChatPage {
    const NAME: &'static str = "TelegraphChatPage";
    type Type = super::TelegraphChatPage;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        TelegraphChatHeader::ensure_type();
        TelegraphMessageRow::ensure_type();
        klass.bind_template();
        klass.bind_template_callbacks();
        klass.install_action(
            "chat.jump-to-message",
            Some(glib::VariantTy::INT64),
            |page, _, parameter| {
                if let Some(message_id) = parameter.and_then(glib::Variant::get::<i64>) {
                    page.imp().jump_to(message_id);
                }
            },
        );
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
impl ObjectImpl for TelegraphChatPage {}
impl WidgetImpl for TelegraphChatPage {}
impl BinImpl for TelegraphChatPage {}

#[gtk::template_callbacks]
impl TelegraphChatPage {
    #[template_callback]
    #[expect(clippy::unused_self, reason = "a template callback")]
    fn on_row_setup(&self, item: &gtk::ListItem) {
        item.set_activatable(false);
        item.set_selectable(false);
        let row: TelegraphMessageRow = glib::Object::new();
        row.bind_property("accessible-text", item, "accessible-label")
            .build();
        item.set_child(Some(&row));
    }

    #[template_callback]
    fn on_row_bind(&self, item: &gtk::ListItem) {
        let (Some(session), Some(chat), Some(message), Some(row)) = (
            self.session.borrow().clone(),
            self.chat.borrow().clone(),
            item.item().and_downcast::<Message>(),
            item.child().and_downcast::<TelegraphMessageRow>(),
        ) else {
            return;
        };
        if let Some(history) = self.history.borrow().as_ref() {
            history.load_replied(session.client(), &message);
        }
        row.bind(&session, &chat, &message);
    }

    #[template_callback]
    #[expect(clippy::unused_self, reason = "a template callback")]
    fn on_row_unbind(&self, item: &gtk::ListItem) {
        if let Some(row) = item.child().and_downcast::<TelegraphMessageRow>() {
            row.unbind();
        }
    }

    /// Scrolls to the target of a jump when it arrives. Without a jump, the first
    /// messages of an opened chat show the newest one (D-024).
    #[template_callback]
    fn on_items_changed(&self, _position: u32, removed: u32, added: u32) {
        if let Some(target) = self.jump_target.get() {
            if self.position_of(target).is_some() {
                self.jump_target.set(None);
                self.scroll_when_allocated(move |page| page.position_of(target));
            }
        } else if removed == 0 && added > 0 && added == self.selection.n_items() {
            self.scroll_when_allocated(|page| page.selection.n_items().checked_sub(1));
        }
    }

    fn jump_to(&self, message_id: i64) {
        let (Some(history), Some(session)) =
            (self.history.borrow().clone(), self.session.borrow().clone())
        else {
            return;
        };
        self.jump_target.set(None);
        match history.jump_to(session.client(), message_id) {
            Some(position) => self.scroll_to(position),
            None => self.jump_target.set(Some(message_id)),
        }
    }

    fn position_of(&self, message_id: i64) -> Option<u32> {
        self.history.borrow().as_ref()?.position_of(message_id)
    }

    fn scroll_to(&self, position: u32) {
        self.list_view
            .scroll_to(position, gtk::ListScrollFlags::NONE, None);
    }

    pub(super) fn show_toast(&self, message: &str) {
        // A toast reads its title as markup.
        let toast = adw::Toast::builder()
            .title(message)
            .use_markup(false)
            .build();
        self.toast_overlay.add_toast(toast);
    }

    fn set_chat(&self, chat: Option<Chat>) {
        if *self.chat.borrow() == chat {
            return;
        }
        self.close_history();
        self.chat.replace(chat);
        let chat = self.chat.borrow().clone();
        let session = self.session.borrow().clone();
        let shown = session.as_ref().zip(chat.as_ref());
        self.header.set_chat(shown);
        self.header_bar.set_show_title(shown.is_some());
        self.menu_button.set_visible(shown.is_some());
        self.stack
            .set_visible_child_name(if shown.is_some() { "history" } else { "empty" });
        if let Some((session, chat)) = shown {
            self.open_history(session, chat);
            session.load_full_info(chat);
        }
        self.obj().notify_chat();
    }

    fn open_history(&self, session: &Session, chat: &Chat) {
        let Some(history) = session.message_history(chat.id()) else {
            return;
        };
        history.open_chat(session.client());
        self.selection
            .set_model(Some(history.upcast_ref::<gio::ListModel>()));
        history.open_at_end(session.client());
        self.history.replace(Some(history));
    }

    /// Closes the chat and drops the history, so that its memory is free.
    fn close_history(&self) {
        self.jump_target.set(None);
        self.selection.set_model(None::<&gio::ListModel>);
        if let Some(history) = self.history.take() {
            history.close_chat();
        }
    }

    /// `GtkListView` can scroll only after its allocation, so wait for a frame.
    /// `position` runs then: more messages can arrive before.
    fn scroll_when_allocated(&self, position: impl Fn(&Self) -> Option<u32> + 'static) {
        let page = self.obj().downgrade();
        self.list_view.add_tick_callback(move |list_view, _| {
            if list_view.height() == 0 {
                return glib::ControlFlow::Continue;
            }
            if let Some(page) = page.upgrade() {
                let imp = page.imp();
                if let Some(position) = position(imp) {
                    imp.scroll_to(position);
                }
            }
            glib::ControlFlow::Break
        });
    }
}
