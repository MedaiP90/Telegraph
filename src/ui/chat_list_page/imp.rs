// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphChatListPage`.

use std::cell::{Cell, RefCell};

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, gdk, glib};
use telegraph_core::ChatListId;

use super::{is_near_end, visible_child};
use crate::session::{Chat, ChatListModel, Session};
use crate::ui::chat_row::TelegraphChatRow;

#[derive(CompositeTemplate, Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::TelegraphChatListPage)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/chat_list_page.ui")]
pub struct TelegraphChatListPage {
    #[template_child]
    stack: TemplateChild<gtk::Stack>,
    #[template_child]
    scrolled: TemplateChild<gtk::ScrolledWindow>,
    #[template_child]
    pub(super) list_view: TemplateChild<gtk::ListView>,
    #[template_child]
    pub(super) selection: TemplateChild<gtk::SingleSelection>,
    /// The highlighted chat. It stays while the chat moves in the list or to another list.
    #[property(get, set = Self::set_active_chat, nullable, explicit_notify)]
    active_chat: RefCell<Option<Chat>>,
    /// Avatar size of the rows.
    #[property(get, set)]
    avatar_size: Cell<i32>,
    /// Number of the current day, for the times of the rows.
    #[property(get, set)]
    today: Cell<i32>,
    /// The account, the list, and its model.
    source: RefCell<Option<(Session, ChatListId, ChatListModel)>>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphChatListPage {
    const NAME: &'static str = "TelegraphChatListPage";
    type Type = super::TelegraphChatListPage;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        // The row template looks up properties of `Chat`.
        Chat::ensure_type();
        klass.bind_template();
        klass.bind_template_callbacks();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for TelegraphChatListPage {
    fn constructed(&self) {
        self.parent_constructed();
        self.watch_scroll();
    }
}

impl WidgetImpl for TelegraphChatListPage {}
impl BinImpl for TelegraphChatListPage {}

#[gtk::template_callbacks]
impl TelegraphChatListPage {
    #[template_callback]
    fn on_selected_item_changed(&self) {
        // No item: the chat moves in the list, or another list highlights its chat.
        if let Some(chat) = self.selection.selected_item().and_downcast::<Chat>() {
            self.set_active_chat(Some(chat));
        }
    }

    /// A chat that moves is removed and added again, so the selection loses it.
    #[template_callback]
    fn on_items_changed(&self, position: u32, _removed: u32, added: u32) {
        self.update_view();
        let Some(active) = self.active_chat.borrow().clone() else {
            return;
        };
        let active = active.upcast::<glib::Object>();
        let moved_to = (position..position + added)
            .find(|&index| self.selection.item(index).as_ref() == Some(&active));
        if let Some(index) = moved_to {
            self.selection.set_selected(index);
        }
    }

    /// Opens the menu of the focused row for the `Menu` key and `Shift+F10`.
    #[template_callback]
    fn on_key_pressed(
        &self,
        key: gdk::Key,
        _code: u32,
        modifiers: gdk::ModifierType,
    ) -> glib::Propagation {
        let is_menu_key = key == gdk::Key::Menu
            || (key == gdk::Key::F10 && modifiers.contains(gdk::ModifierType::SHIFT_MASK));
        // The focus is on the list item widget, the parent of the row.
        let row = self
            .obj()
            .root()
            .and_then(|root| root.focus())
            .and_then(|item| item.first_child())
            .and_downcast::<TelegraphChatRow>();
        match row {
            Some(row) if is_menu_key => {
                row.popup_menu();
                glib::Propagation::Stop
            }
            _ => glib::Propagation::Proceed,
        }
    }

    #[template_callback]
    fn on_row_setup(&self, item: &glib::Object) {
        let Some((_, list, _)) = self.source.borrow().clone() else {
            return;
        };
        let item = list_item(item);
        let row = TelegraphChatRow::new(list);
        self.obj()
            .bind_property("avatar-size", &row, "avatar-size")
            .sync_create()
            .build();
        self.obj().bind_property("today", &row, "today").build();
        row.bind_property("accessible-text", item, "accessible-label")
            .build();
        item.set_child(Some(&row));
    }

    #[template_callback]
    fn on_row_bind(&self, item: &glib::Object) {
        let item = list_item(item);
        let (Some((session, ..)), Some(chat), Some(row)) = (
            self.source.borrow().clone(),
            item.item().and_downcast::<Chat>(),
            item.child().and_downcast::<TelegraphChatRow>(),
        ) else {
            return;
        };
        row.bind(&session, &chat);
    }

    #[template_callback]
    #[expect(clippy::unused_self, reason = "a template callback gets the instance")]
    fn on_row_unbind(&self, item: &glib::Object) {
        if let Some(row) = list_item(item).child().and_downcast::<TelegraphChatRow>() {
            row.unbind();
        }
    }

    pub(super) fn set_session(&self, session: &Session, list: ChatListId) {
        let model = session.chat_list(list);
        self.source
            .replace(Some((session.clone(), list, model.clone())));
        self.selection.set_model(Some(&model));
        // The model lives longer than the widget, so the handlers hold weak references.
        model.connect_is_fully_loaded_notify(glib::clone!(
            #[weak(rename_to = page)]
            self.obj(),
            move |_| page.imp().update_view()
        ));
        model.connect_loaded_pages_notify(glib::clone!(
            #[weak(rename_to = page)]
            self.obj(),
            move |_| page.imp().load_after_layout()
        ));
        self.update_view();
    }

    pub(super) fn list(&self) -> Option<ChatListId> {
        self.source.borrow().as_ref().map(|(_, list, _)| *list)
    }

    fn set_active_chat(&self, chat: Option<Chat>) {
        if *self.active_chat.borrow() == chat {
            return;
        }
        self.active_chat.replace(chat);
        self.select_active_chat();
        self.obj().notify_active_chat();
    }

    /// Highlights the active chat, or nothing if this list does not have it.
    fn select_active_chat(&self) {
        let active = self
            .active_chat
            .borrow()
            .clone()
            .and_upcast::<glib::Object>();
        let position = active.and_then(|chat| {
            (0..self.selection.n_items())
                .find(|&index| self.selection.item(index).as_ref() == Some(&chat))
        });
        self.selection
            .set_selected(position.unwrap_or(gtk::INVALID_LIST_POSITION));
    }

    fn update_view(&self) {
        let is_fully_loaded = self
            .source
            .borrow()
            .as_ref()
            .is_some_and(|(_, _, model)| model.is_fully_loaded());
        self.stack
            .set_visible_child_name(visible_child(self.selection.n_items(), is_fully_loaded));
    }

    fn watch_scroll(&self) {
        let adjustment = self.scrolled.vadjustment();
        adjustment.connect_value_changed(glib::clone!(
            #[weak(rename_to = page)]
            self.obj(),
            move |_| page.imp().load_if_needed()
        ));
        // The size of the content or of the view changed.
        adjustment.connect_changed(glib::clone!(
            #[weak(rename_to = page)]
            self.obj(),
            move |_| page.imp().load_if_needed()
        ));
    }

    /// Looks again after the chats of the page are in the list and have a size.
    fn load_after_layout(&self) {
        glib::idle_add_local_once(glib::clone!(
            #[weak(rename_to = page)]
            self.obj(),
            move || page.imp().load_if_needed()
        ));
    }

    /// Loads the next page if the list is empty or the view is near its end.
    // ponytail: a failed first page loads again only after the next login.
    fn load_if_needed(&self) {
        let Some((session, _, model)) = self.source.borrow().clone() else {
            return;
        };
        let adjustment = self.scrolled.vadjustment();
        let is_near_end = self.scrolled.is_mapped()
            && is_near_end(
                adjustment.value(),
                adjustment.page_size(),
                adjustment.upper(),
            );
        if self.selection.n_items() == 0 || is_near_end {
            model.load_more(session.client());
        }
    }
}

fn list_item(item: &glib::Object) -> &gtk::ListItem {
    item.downcast_ref()
        .expect("internal error: a list view factory gives list items")
}
