// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphPasswordRecoveryDialog`.

use std::cell::Cell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

use crate::ui::login::next_button::TelegraphNextButton;
use crate::ui::login::page_session::PageSession;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/login/password_recovery_dialog.ui")]
pub struct TelegraphPasswordRecoveryDialog {
    #[template_child]
    pub toast_overlay: TemplateChild<adw::ToastOverlay>,
    #[template_child]
    pub stack: TemplateChild<gtk::Stack>,
    #[template_child]
    pub code_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub code_row: TemplateChild<adw::EntryRow>,
    #[template_child]
    pub code_button: TemplateChild<TelegraphNextButton>,
    #[template_child]
    pub password_row: TemplateChild<adw::PasswordEntryRow>,
    #[template_child]
    pub repeat_row: TemplateChild<adw::PasswordEntryRow>,
    #[template_child]
    pub hint_row: TemplateChild<adw::EntryRow>,
    #[template_child]
    pub mismatch_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub password_button: TemplateChild<TelegraphNextButton>,
    pub session: PageSession,
    /// A request of this dialog runs.
    pub busy: Cell<bool>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphPasswordRecoveryDialog {
    const NAME: &'static str = "TelegraphPasswordRecoveryDialog";
    type Type = super::TelegraphPasswordRecoveryDialog;
    type ParentType = adw::Dialog;

    fn class_init(klass: &mut Self::Class) {
        TelegraphNextButton::ensure_type();
        klass.bind_template();
        klass.bind_template_callbacks();
        klass.install_action("recovery.check-code", None, |dialog, _, _| {
            dialog.check_code();
        });
        klass.install_action("recovery.recover", None, |dialog, _, _| dialog.recover());
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[gtk::template_callbacks]
impl TelegraphPasswordRecoveryDialog {
    #[template_callback]
    fn on_code_changed(&self) {
        self.obj().on_code_edited();
    }

    #[template_callback]
    fn on_code_activated(&self) {
        // The action is disabled while there is no code. Then Enter does nothing.
        let _ = self.obj().activate_action("recovery.check-code", None);
    }

    #[template_callback]
    fn on_password_changed(&self) {
        self.obj().update_actions();
    }

    #[template_callback]
    fn on_password_activated(&self) {
        // The action is disabled while the passwords are not valid. Then Enter does nothing.
        let _ = self.obj().activate_action("recovery.recover", None);
    }
}

impl ObjectImpl for TelegraphPasswordRecoveryDialog {}

impl WidgetImpl for TelegraphPasswordRecoveryDialog {}

impl AdwDialogImpl for TelegraphPasswordRecoveryDialog {
    fn closed(&self) {
        self.obj().clear_secrets();
    }
}
