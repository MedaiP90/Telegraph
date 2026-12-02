// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphLoginPlaceholderPage`.

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

use crate::ui::primary_menu_button::TelegraphPrimaryMenuButton;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/login/placeholder_page.ui")]
pub struct TelegraphLoginPlaceholderPage {
    #[template_child]
    pub status_page: TemplateChild<adw::StatusPage>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphLoginPlaceholderPage {
    const NAME: &'static str = "TelegraphLoginPlaceholderPage";
    type Type = super::TelegraphLoginPlaceholderPage;
    type ParentType = adw::NavigationPage;

    fn class_init(klass: &mut Self::Class) {
        TelegraphPrimaryMenuButton::ensure_type();
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphLoginPlaceholderPage {}
impl WidgetImpl for TelegraphLoginPlaceholderPage {}
impl NavigationPageImpl for TelegraphLoginPlaceholderPage {}
