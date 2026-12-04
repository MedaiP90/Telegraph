// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphLinkDialog`.

use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/link_dialog.ui")]
pub struct TelegraphLinkDialog {
    #[template_child]
    pub(super) entry: TemplateChild<gtk::Entry>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphLinkDialog {
    const NAME: &'static str = "TelegraphLinkDialog";
    type Type = super::TelegraphLinkDialog;
    type ParentType = adw::AlertDialog;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphLinkDialog {}
impl WidgetImpl for TelegraphLinkDialog {}
impl AdwDialogImpl for TelegraphLinkDialog {}
impl AdwAlertDialogImpl for TelegraphLinkDialog {}
