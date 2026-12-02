// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphLoginCodePage`.

use std::cell::{Cell, RefCell};
use std::time::Instant;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

use super::text::CodeInput;
use crate::ui::login::login_view::REFRESH_ACTION;
use crate::ui::login::next_button::TelegraphNextButton;
use crate::ui::login::page_session::PageSession;
use crate::ui::primary_menu_button::TelegraphPrimaryMenuButton;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/login/code_page.ui")]
pub struct TelegraphLoginCodePage {
    #[template_child]
    pub status_page: TemplateChild<adw::StatusPage>,
    #[template_child]
    pub form: TemplateChild<gtk::ListBox>,
    #[template_child]
    pub code_row: TemplateChild<adw::EntryRow>,
    #[template_child]
    pub fragment_button: TemplateChild<gtk::LinkButton>,
    #[template_child]
    pub next_button: TemplateChild<TelegraphNextButton>,
    #[template_child]
    pub resend_button: TemplateChild<gtk::Button>,
    pub session: PageSession,
    /// Input rules of the current code. `None` until the page shows a code.
    pub input: Cell<Option<CodeInput>>,
    /// Time when a resend becomes possible.
    pub resend_at: Cell<Option<Instant>>,
    /// Timer of the countdown. It runs only while the page is mapped.
    pub countdown: RefCell<Option<glib::SourceId>>,
    /// A request of this page runs.
    pub busy: Cell<bool>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphLoginCodePage {
    const NAME: &'static str = "TelegraphLoginCodePage";
    type Type = super::TelegraphLoginCodePage;
    type ParentType = adw::NavigationPage;

    fn class_init(klass: &mut Self::Class) {
        TelegraphNextButton::ensure_type();
        TelegraphPrimaryMenuButton::ensure_type();
        klass.bind_template();
        klass.bind_template_callbacks();
        klass.install_action("login.next", None, |page, _, _| page.submit());
        klass.install_action("login.resend", None, |page, _, _| page.resend());
        klass.install_action(REFRESH_ACTION, None, |page, _, _| page.refresh());
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[gtk::template_callbacks]
impl TelegraphLoginCodePage {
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

impl ObjectImpl for TelegraphLoginCodePage {}

impl WidgetImpl for TelegraphLoginCodePage {
    fn map(&self) {
        self.parent_map();
        self.obj().start_countdown();
    }

    fn unmap(&self) {
        self.obj().stop_countdown();
        self.parent_unmap();
    }
}

impl NavigationPageImpl for TelegraphLoginCodePage {
    fn shown(&self) {
        self.parent_shown();
        self.code_row.grab_focus();
    }
}
