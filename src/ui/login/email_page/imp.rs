// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphLoginEmailPage`.

use std::cell::Cell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

use crate::ui::login::entry::ERROR_CLASS;
use crate::ui::login::next_button::TelegraphNextButton;
use crate::ui::login::page_session::PageSession;
use crate::ui::primary_menu_button::TelegraphPrimaryMenuButton;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/login/email_page.ui")]
pub struct TelegraphLoginEmailPage {
    #[template_child]
    pub form: TemplateChild<gtk::ListBox>,
    #[template_child]
    pub email_row: TemplateChild<adw::EntryRow>,
    #[template_child]
    pub provider_note: TemplateChild<gtk::Label>,
    #[template_child]
    pub next_button: TemplateChild<TelegraphNextButton>,
    pub session: PageSession,
    /// A request of this page runs.
    pub busy: Cell<bool>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphLoginEmailPage {
    const NAME: &'static str = "TelegraphLoginEmailPage";
    type Type = super::TelegraphLoginEmailPage;
    type ParentType = adw::NavigationPage;

    fn class_init(klass: &mut Self::Class) {
        TelegraphNextButton::ensure_type();
        TelegraphPrimaryMenuButton::ensure_type();
        klass.bind_template();
        klass.bind_template_callbacks();
        klass.install_action("login.next", None, |page, _, _| page.submit());
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[gtk::template_callbacks]
impl TelegraphLoginEmailPage {
    #[template_callback]
    fn on_email_changed(&self) {
        self.email_row.remove_css_class(ERROR_CLASS);
        self.obj().update_actions();
    }

    #[template_callback]
    fn on_email_activated(&self) {
        // The action is disabled while the address is not plausible. Then Enter does nothing.
        let _ = self.obj().activate_action("login.next", None);
    }
}

impl ObjectImpl for TelegraphLoginEmailPage {}

impl WidgetImpl for TelegraphLoginEmailPage {}

impl NavigationPageImpl for TelegraphLoginEmailPage {
    fn shown(&self) {
        self.parent_shown();
        self.email_row.grab_focus();
    }
}
