// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphProxyPage`.

use std::cell::{Cell, OnceCell};

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

use crate::ui::page_session::PageSession;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/proxy_dialog/proxy_page.ui")]
pub struct TelegraphProxyPage {
    #[template_child]
    pub toast_overlay: TemplateChild<adw::ToastOverlay>,
    #[template_child]
    pub form: TemplateChild<adw::PreferencesPage>,
    #[template_child]
    pub type_row: TemplateChild<adw::ComboRow>,
    #[template_child]
    pub server_row: TemplateChild<adw::EntryRow>,
    #[template_child]
    pub port_row: TemplateChild<adw::SpinRow>,
    #[template_child]
    pub login_group: TemplateChild<adw::PreferencesGroup>,
    #[template_child]
    pub username_row: TemplateChild<adw::EntryRow>,
    #[template_child]
    pub password_row: TemplateChild<adw::PasswordEntryRow>,
    #[template_child]
    pub http_only_row: TemplateChild<adw::SwitchRow>,
    #[template_child]
    pub secret_group: TemplateChild<adw::PreferencesGroup>,
    #[template_child]
    pub secret_row: TemplateChild<adw::PasswordEntryRow>,
    #[template_child]
    pub secret_error_label: TemplateChild<gtk::Label>,
    pub session: PageSession,
    /// ID and enabled state of the edited proxy. Not set for a new proxy.
    pub edited: OnceCell<(i32, bool)>,
    /// A request of this page runs.
    pub busy: Cell<bool>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphProxyPage {
    const NAME: &'static str = "TelegraphProxyPage";
    type Type = super::TelegraphProxyPage;
    type ParentType = adw::NavigationPage;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.bind_template_callbacks();
        klass.install_action("proxy-page.save", None, |page, _, _| page.save());
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[gtk::template_callbacks]
impl TelegraphProxyPage {
    #[template_callback]
    fn on_type_changed(&self) {
        self.obj().update_fields();
    }

    #[template_callback]
    fn on_input_changed(&self) {
        self.obj().update_validity();
    }

    #[template_callback]
    fn on_entry_activated(&self) {
        // The action is disabled while the input is not valid. Then Enter does nothing.
        let _ = self.obj().activate_action("proxy-page.save", None);
    }
}

impl ObjectImpl for TelegraphProxyPage {}

impl WidgetImpl for TelegraphProxyPage {}

impl NavigationPageImpl for TelegraphProxyPage {
    fn shown(&self) {
        self.parent_shown();
        self.server_row.grab_focus();
    }
}
