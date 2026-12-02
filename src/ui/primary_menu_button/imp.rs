// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphPrimaryMenuButton`.

use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/primary_menu_button.ui")]
pub struct TelegraphPrimaryMenuButton;

#[glib::object_subclass]
impl ObjectSubclass for TelegraphPrimaryMenuButton {
    const NAME: &'static str = "TelegraphPrimaryMenuButton";
    type Type = super::TelegraphPrimaryMenuButton;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphPrimaryMenuButton {}
impl WidgetImpl for TelegraphPrimaryMenuButton {}
impl BinImpl for TelegraphPrimaryMenuButton {}
