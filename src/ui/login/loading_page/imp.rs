// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphLoadingPage`.

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

use crate::ui::primary_menu_button::TelegraphPrimaryMenuButton;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/login/loading_page.ui")]
pub struct TelegraphLoadingPage;

#[glib::object_subclass]
impl ObjectSubclass for TelegraphLoadingPage {
    const NAME: &'static str = "TelegraphLoadingPage";
    type Type = super::TelegraphLoadingPage;
    type ParentType = adw::NavigationPage;

    fn class_init(klass: &mut Self::Class) {
        TelegraphPrimaryMenuButton::ensure_type();
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphLoadingPage {}

impl WidgetImpl for TelegraphLoadingPage {}
impl NavigationPageImpl for TelegraphLoadingPage {}
