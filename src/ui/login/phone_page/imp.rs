// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphLoginPhonePage`.

use std::cell::{Cell, RefCell};

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, gio, glib};

use crate::config;
use crate::session::Country;
use crate::ui::login::next_button::TelegraphNextButton;
use crate::ui::login::page_session::PageSession;
use crate::ui::primary_menu_button::TelegraphPrimaryMenuButton;

#[derive(CompositeTemplate, Debug)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/login/phone_page.ui")]
pub struct TelegraphLoginPhonePage {
    #[template_child]
    pub status_page: TemplateChild<adw::StatusPage>,
    #[template_child]
    pub form: TemplateChild<gtk::ListBox>,
    #[template_child]
    pub country_row: TemplateChild<adw::ActionRow>,
    #[template_child]
    pub calling_code_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub number_row: TemplateChild<adw::EntryRow>,
    #[template_child]
    pub next_button: TemplateChild<TelegraphNextButton>,
    pub session: PageSession,
    /// Visible countries, for the country dialog.
    pub countries: gio::ListStore,
    /// Calling code of the shown country, without `+`. Empty if there is none.
    pub calling_code: RefCell<String>,
    /// A request of this page runs.
    pub busy: Cell<bool>,
}

impl Default for TelegraphLoginPhonePage {
    fn default() -> Self {
        Self {
            status_page: TemplateChild::default(),
            form: TemplateChild::default(),
            country_row: TemplateChild::default(),
            calling_code_label: TemplateChild::default(),
            number_row: TemplateChild::default(),
            next_button: TemplateChild::default(),
            session: PageSession::default(),
            countries: gio::ListStore::new::<Country>(),
            calling_code: RefCell::default(),
            busy: Cell::default(),
        }
    }
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphLoginPhonePage {
    const NAME: &'static str = "TelegraphLoginPhonePage";
    type Type = super::TelegraphLoginPhonePage;
    type ParentType = adw::NavigationPage;

    fn class_init(klass: &mut Self::Class) {
        TelegraphNextButton::ensure_type();
        TelegraphPrimaryMenuButton::ensure_type();
        klass.bind_template();
        klass.bind_template_callbacks();
        klass.install_action("login.next", None, |page, _, _| page.submit());
        klass.install_action("login.choose-country", None, |page, _, _| {
            page.choose_country();
        });
        klass.install_action("login.qr-code", None, |page, _, _| page.request_qr_code());
        // Task M1-09 adds the dialog and enables the action.
        klass.install_action("login.proxy-settings", None, |_, _, _| {});
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[gtk::template_callbacks]
impl TelegraphLoginPhonePage {
    #[template_callback]
    fn on_number_changed(&self) {
        self.obj().update_actions();
        self.obj().look_up_number();
    }

    #[template_callback]
    fn on_number_activated(&self) {
        // The action is disabled while the number is not plausible. Then Enter does nothing.
        let _ = self.obj().activate_action("login.next", None);
    }
}

impl ObjectImpl for TelegraphLoginPhonePage {
    fn constructed(&self) {
        self.parent_constructed();
        self.status_page.set_icon_name(Some(config::APP_ID));
        let page = self.obj();
        page.action_set_enabled("login.proxy-settings", false);
        page.show_country(None, "");
    }
}

impl WidgetImpl for TelegraphLoginPhonePage {}

impl NavigationPageImpl for TelegraphLoginPhonePage {
    fn shown(&self) {
        self.parent_shown();
        self.number_row.grab_focus();
    }
}
