// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphLoginPasswordPage`.

use std::cell::Cell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

use crate::ui::login::entry::ERROR_CLASS;
use crate::ui::login::login_view::REFRESH_ACTION;
use crate::ui::login::next_button::TelegraphNextButton;
use crate::ui::login::page_session::PageSession;
use crate::ui::login::password_recovery_dialog::TelegraphPasswordRecoveryDialog;
use crate::ui::primary_menu_button::TelegraphPrimaryMenuButton;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/login/password_page.ui")]
pub struct TelegraphLoginPasswordPage {
    #[template_child]
    pub form: TemplateChild<gtk::ListBox>,
    #[template_child]
    pub password_row: TemplateChild<adw::PasswordEntryRow>,
    #[template_child]
    pub hint_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub next_button: TemplateChild<TelegraphNextButton>,
    pub session: PageSession,
    /// A request of this page runs.
    pub busy: Cell<bool>,
    /// The open recovery dialog.
    pub recovery_dialog: glib::WeakRef<TelegraphPasswordRecoveryDialog>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphLoginPasswordPage {
    const NAME: &'static str = "TelegraphLoginPasswordPage";
    type Type = super::TelegraphLoginPasswordPage;
    type ParentType = adw::NavigationPage;

    fn class_init(klass: &mut Self::Class) {
        TelegraphNextButton::ensure_type();
        TelegraphPrimaryMenuButton::ensure_type();
        klass.bind_template();
        klass.bind_template_callbacks();
        klass.install_action("login.next", None, |page, _, _| page.submit());
        klass.install_action("login.forgot-password", None, |page, _, _| {
            page.forgot_password();
        });
        klass.install_action(REFRESH_ACTION, None, |page, _, _| page.refresh());
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[gtk::template_callbacks]
impl TelegraphLoginPasswordPage {
    #[template_callback]
    fn on_password_changed(&self) {
        // The submit empties the entry. The error mark must survive that.
        if !self.password_row.text().is_empty() {
            self.password_row.remove_css_class(ERROR_CLASS);
        }
        self.obj().update_actions();
    }

    #[template_callback]
    fn on_password_activated(&self) {
        // The action is disabled while the entry is empty. Then Enter does nothing.
        let _ = self.obj().activate_action("login.next", None);
    }
}

impl ObjectImpl for TelegraphLoginPasswordPage {}

impl WidgetImpl for TelegraphLoginPasswordPage {
    /// The login step ended. Its recovery dialog is not valid anymore.
    fn unroot(&self) {
        if let Some(dialog) = self.recovery_dialog.upgrade() {
            dialog.force_close();
        }
        self.parent_unroot();
    }
}

impl NavigationPageImpl for TelegraphLoginPasswordPage {
    fn shown(&self) {
        self.parent_shown();
        self.password_row.grab_focus();
    }
}
