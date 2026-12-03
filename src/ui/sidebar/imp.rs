// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphSidebar`.

use std::cell::{Cell, RefCell};

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, glib};

use telegraph_core::ChatListId;

use crate::session::{Chat, Session};
use crate::ui::chat_row::{TelegraphChatRow, day_number};
use crate::ui::primary_menu_button::TelegraphPrimaryMenuButton;

/// Avatar size of a row on a wide view, in pixels.
const AVATAR_SIZE: i32 = 48;
/// A timer does not count the suspend time, so look at the date often.
const DATE_CHECK_SECONDS: u32 = 60;

#[derive(CompositeTemplate, Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::TelegraphSidebar)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/sidebar.ui")]
pub struct TelegraphSidebar {
    #[template_child]
    pub list_view: TemplateChild<gtk::ListView>,
    #[template_child]
    pub selection: TemplateChild<gtk::SingleSelection>,
    /// The chat that the user selected. It stays while the chat moves in the list.
    #[property(get, nullable)]
    active_chat: RefCell<Option<Chat>>,
    /// Avatar size of the rows. A narrow view makes it smaller.
    #[property(get, set)]
    avatar_size: Cell<i32>,
    /// Number of the current day, for the times of the rows.
    #[property(get, set = Self::set_today, explicit_notify)]
    today: Cell<i32>,
    /// The account of the chats. The rows need it.
    pub(super) session: RefCell<Option<Session>>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphSidebar {
    const NAME: &'static str = "TelegraphSidebar";
    type Type = super::TelegraphSidebar;
    type ParentType = adw::NavigationPage;

    fn class_init(klass: &mut Self::Class) {
        TelegraphPrimaryMenuButton::ensure_type();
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
impl ObjectImpl for TelegraphSidebar {
    fn constructed(&self) {
        self.parent_constructed();
        self.obj().set_avatar_size(AVATAR_SIZE);
        self.watch_date();
    }
}
impl WidgetImpl for TelegraphSidebar {}
impl NavigationPageImpl for TelegraphSidebar {}

#[gtk::template_callbacks]
impl TelegraphSidebar {
    #[template_callback]
    fn on_selected_item_changed(&self) {
        // No item: the chat moves in the list, or the user removed the highlight.
        if let Some(chat) = self.selection.selected_item().and_downcast::<Chat>() {
            self.set_active_chat(Some(chat));
        }
    }

    /// A chat that moves is removed and added again, so the selection loses it.
    #[template_callback]
    fn on_items_changed(&self, position: u32, _removed: u32, added: u32) {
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

    #[template_callback]
    fn on_row_setup(&self, item: &glib::Object) {
        let item = list_item(item);
        let row = TelegraphChatRow::new(ChatListId::Main);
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
        let (Some(session), Some(chat), Some(row)) = (
            self.session.borrow().clone(),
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

    fn watch_date(&self) {
        glib::timeout_add_seconds_local(
            DATE_CHECK_SECONDS,
            glib::clone!(
                #[weak(rename_to = sidebar)]
                self.obj(),
                #[upgrade_or]
                glib::ControlFlow::Break,
                move || {
                    if let Ok(now) = glib::DateTime::now_local() {
                        sidebar.set_today(day_number(&now));
                    }
                    glib::ControlFlow::Continue
                }
            ),
        );
    }

    fn set_today(&self, day: i32) {
        if self.today.replace(day) != day {
            self.obj().notify_today();
        }
    }

    pub(super) fn set_active_chat(&self, chat: Option<Chat>) {
        if *self.active_chat.borrow() == chat {
            return;
        }
        self.active_chat.replace(chat);
        self.obj().notify_active_chat();
    }
}

fn list_item(item: &glib::Object) -> &gtk::ListItem {
    item.downcast_ref()
        .expect("internal error: a list view factory gives list items")
}
