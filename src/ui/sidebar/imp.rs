// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphSidebar`.

use std::cell::RefCell;

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, glib};

use crate::session::Chat;
use crate::ui::primary_menu_button::TelegraphPrimaryMenuButton;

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
impl ObjectImpl for TelegraphSidebar {}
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

    pub(super) fn set_active_chat(&self, chat: Option<Chat>) {
        if *self.active_chat.borrow() == chat {
            return;
        }
        self.active_chat.replace(chat);
        self.obj().notify_active_chat();
    }
}
