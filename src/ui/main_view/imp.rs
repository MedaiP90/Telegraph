// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphMainView`.

use std::cell::RefCell;

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, glib};

use crate::session::Chat;
use crate::ui::sidebar::TelegraphSidebar;

#[derive(CompositeTemplate, Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::TelegraphMainView)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/main_view.ui")]
pub struct TelegraphMainView {
    #[template_child]
    pub split_view: TemplateChild<adw::NavigationSplitView>,
    #[template_child]
    pub sidebar: TemplateChild<TelegraphSidebar>,
    /// The chat that the content page shows.
    #[property(get, set = Self::set_active_chat, nullable, explicit_notify)]
    active_chat: RefCell<Option<Chat>>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphMainView {
    const NAME: &'static str = "TelegraphMainView";
    type Type = super::TelegraphMainView;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        TelegraphSidebar::ensure_type();
        klass.bind_template();
        klass.bind_template_callbacks();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for TelegraphMainView {
    fn constructed(&self) {
        self.parent_constructed();
        self.sidebar
            .bind_property("active-chat", &*self.obj(), "active-chat")
            .build();
    }
}

impl WidgetImpl for TelegraphMainView {}
impl BinImpl for TelegraphMainView {}

#[gtk::template_callbacks]
impl TelegraphMainView {
    /// The user went back on a narrow view: the list has no highlighted chat there.
    #[template_callback]
    fn on_show_content_changed(&self) {
        if self.split_view.is_collapsed() && !self.split_view.shows_content() {
            self.sidebar.clear_selection();
        }
    }

    fn set_active_chat(&self, chat: Option<Chat>) {
        if *self.active_chat.borrow() == chat {
            return;
        }
        let has_chat = chat.is_some();
        self.active_chat.replace(chat);
        // A wide view always shows the content. A narrow view moves to it.
        if has_chat {
            self.split_view.set_show_content(true);
        }
        self.obj().notify_active_chat();
    }
}
