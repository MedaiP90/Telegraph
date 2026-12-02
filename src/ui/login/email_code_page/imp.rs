// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphLoginEmailCodePage`.

use std::cell::Cell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

use crate::ui::login::code_page::CodeInput;
use crate::ui::login::login_view::REFRESH_ACTION;
use crate::ui::login::next_button::TelegraphNextButton;
use crate::ui::login::page_session::PageSession;
use crate::ui::primary_menu_button::TelegraphPrimaryMenuButton;

#[derive(CompositeTemplate, Debug)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/login/email_code_page.ui")]
pub struct TelegraphLoginEmailCodePage {
    #[template_child]
    pub status_page: TemplateChild<adw::StatusPage>,
    #[template_child]
    pub form: TemplateChild<gtk::ListBox>,
    #[template_child]
    pub code_row: TemplateChild<adw::EntryRow>,
    #[template_child]
    pub next_button: TemplateChild<TelegraphNextButton>,
    #[template_child]
    pub reset_box: TemplateChild<gtk::Box>,
    #[template_child]
    pub reset_label: TemplateChild<gtk::Label>,
    pub session: PageSession,
    /// Input rules of the current code.
    pub input: Cell<CodeInput>,
    /// A request of this page runs.
    pub busy: Cell<bool>,
}

impl Default for TelegraphLoginEmailCodePage {
    fn default() -> Self {
        Self {
            status_page: TemplateChild::default(),
            form: TemplateChild::default(),
            code_row: TemplateChild::default(),
            next_button: TemplateChild::default(),
            reset_box: TemplateChild::default(),
            reset_label: TemplateChild::default(),
            session: PageSession::default(),
            input: Cell::new(CodeInput::Digits(None)),
            busy: Cell::default(),
        }
    }
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphLoginEmailCodePage {
    const NAME: &'static str = "TelegraphLoginEmailCodePage";
    type Type = super::TelegraphLoginEmailCodePage;
    type ParentType = adw::NavigationPage;

    fn class_init(klass: &mut Self::Class) {
        TelegraphNextButton::ensure_type();
        TelegraphPrimaryMenuButton::ensure_type();
        klass.bind_template();
        klass.bind_template_callbacks();
        klass.install_action("login.next", None, |page, _, _| page.submit());
        klass.install_action("login.reset-email", None, |page, _, _| page.reset_email());
        klass.install_action(REFRESH_ACTION, None, |page, _, _| page.refresh());
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[gtk::template_callbacks]
impl TelegraphLoginEmailCodePage {
    #[template_callback]
    fn on_code_changed(&self) {
        self.obj().check_input();
    }

    #[template_callback]
    fn on_code_activated(&self) {
        // The action is disabled while there is no code. Then Enter does nothing.
        let _ = self.obj().activate_action("login.next", None);
    }
}

impl ObjectImpl for TelegraphLoginEmailCodePage {}

impl WidgetImpl for TelegraphLoginEmailCodePage {}

impl NavigationPageImpl for TelegraphLoginEmailCodePage {
    fn shown(&self) {
        self.parent_shown();
        self.code_row.grab_focus();
    }
}
