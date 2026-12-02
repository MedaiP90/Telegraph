// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphLoginRegistrationPage`.

use std::cell::Cell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

use crate::ui::login::next_button::TelegraphNextButton;
use crate::ui::login::page_session::PageSession;
use crate::ui::login::terms_dialog::TelegraphTermsDialog;
use crate::ui::primary_menu_button::TelegraphPrimaryMenuButton;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/login/registration_page.ui")]
pub struct TelegraphLoginRegistrationPage {
    #[template_child]
    pub form: TemplateChild<gtk::ListBox>,
    #[template_child]
    pub first_name_row: TemplateChild<adw::EntryRow>,
    #[template_child]
    pub last_name_row: TemplateChild<adw::EntryRow>,
    #[template_child]
    pub terms_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub next_button: TemplateChild<TelegraphNextButton>,
    pub session: PageSession,
    /// A request of this page runs.
    pub busy: Cell<bool>,
    /// The user agreed to the terms in the dialog.
    pub agreed: Cell<bool>,
    /// The last terms dialog.
    pub terms_dialog: glib::WeakRef<TelegraphTermsDialog>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphLoginRegistrationPage {
    const NAME: &'static str = "TelegraphLoginRegistrationPage";
    type Type = super::TelegraphLoginRegistrationPage;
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
impl TelegraphLoginRegistrationPage {
    #[template_callback]
    fn on_first_name_changed(&self) {
        self.obj().update_actions();
    }

    #[template_callback]
    fn on_name_activated(&self) {
        // The action is disabled while there is no first name. Then Enter does nothing.
        let _ = self.obj().activate_action("login.next", None);
    }

    /// The link of the label opens the terms in the app, not in a browser.
    #[template_callback]
    fn on_terms_link_activated(&self) -> bool {
        self.obj().show_terms();
        true
    }
}

impl ObjectImpl for TelegraphLoginRegistrationPage {}

impl WidgetImpl for TelegraphLoginRegistrationPage {
    /// The login step ended. Its terms dialog is not valid anymore.
    fn unroot(&self) {
        if let Some(dialog) = self.terms_dialog.upgrade() {
            dialog.force_close();
        }
        self.parent_unroot();
    }
}

impl NavigationPageImpl for TelegraphLoginRegistrationPage {
    fn shown(&self) {
        self.parent_shown();
        self.first_name_row.grab_focus();
        if self.obj().needs_consent() {
            self.obj().ask_consent();
        }
    }
}
