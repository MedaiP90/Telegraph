// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphTermsDialog`.

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, glib};

use crate::ui::formatted_text::TelegraphFormattedText;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/login/terms_dialog.ui")]
pub struct TelegraphTermsDialog {
    #[template_child]
    pub text: TemplateChild<TelegraphFormattedText>,
    #[template_child]
    pub consent_buttons: TemplateChild<gtk::Box>,
    #[template_child]
    pub decline_button: TemplateChild<gtk::Button>,
    #[template_child]
    pub agree_button: TemplateChild<gtk::Button>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphTermsDialog {
    const NAME: &'static str = "TelegraphTermsDialog";
    type Type = super::TelegraphTermsDialog;
    type ParentType = adw::Dialog;

    fn class_init(klass: &mut Self::Class) {
        TelegraphFormattedText::ensure_type();
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphTermsDialog {}
impl WidgetImpl for TelegraphTermsDialog {}
impl AdwDialogImpl for TelegraphTermsDialog {}
