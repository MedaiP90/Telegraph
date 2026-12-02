// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphLoginPlaceholderPage`.

use std::cell::{Cell, OnceCell};

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

use crate::ui::login::next_button::TelegraphNextButton;
use crate::ui::login::routing::LoginPage;
use crate::ui::primary_menu_button::TelegraphPrimaryMenuButton;

#[derive(CompositeTemplate, Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::TelegraphLoginPlaceholderPage)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/login/placeholder_page.ui")]
pub struct TelegraphLoginPlaceholderPage {
    #[template_child]
    pub status_page: TemplateChild<adw::StatusPage>,
    #[template_child]
    pub form: TemplateChild<gtk::Box>,
    #[template_child]
    pub entry_row: TemplateChild<adw::EntryRow>,
    #[template_child]
    pub password_row: TemplateChild<adw::PasswordEntryRow>,
    #[template_child]
    pub next_button: TemplateChild<TelegraphNextButton>,
    pub page: OnceCell<LoginPage>,
    /// A request of this page runs.
    #[property(get, set)]
    busy: Cell<bool>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphLoginPlaceholderPage {
    const NAME: &'static str = "TelegraphLoginPlaceholderPage";
    type Type = super::TelegraphLoginPlaceholderPage;
    type ParentType = adw::NavigationPage;

    fn class_init(klass: &mut Self::Class) {
        TelegraphNextButton::ensure_type();
        TelegraphPrimaryMenuButton::ensure_type();
        klass.bind_template();
        klass.bind_template_callbacks();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[gtk::template_callbacks]
impl TelegraphLoginPlaceholderPage {
    #[template_callback]
    fn on_submit(&self) {
        self.obj().submit();
    }
}

#[glib::derived_properties]
impl ObjectImpl for TelegraphLoginPlaceholderPage {
    fn constructed(&self) {
        self.parent_constructed();
        let page = self.obj();
        page.bind_property("busy", &*self.form, "sensitive")
            .invert_boolean()
            .sync_create()
            .build();
        page.bind_property("busy", &*self.next_button, "busy")
            .sync_create()
            .build();
        // An insensitive form loses the keyboard focus. Give it back after the request.
        page.connect_busy_notify(|page| {
            if !page.busy() {
                page.focus_entry();
            }
        });
    }
}

impl WidgetImpl for TelegraphLoginPlaceholderPage {}

impl NavigationPageImpl for TelegraphLoginPlaceholderPage {
    fn shown(&self) {
        self.parent_shown();
        self.obj().focus_entry();
    }
}
