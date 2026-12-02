// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphLoginQrPage`.

use std::cell::OnceCell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

use crate::session::Session;
use crate::ui::login::login_view::REFRESH_ACTION;
use crate::ui::primary_menu_button::TelegraphPrimaryMenuButton;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/login/qr_page.ui")]
pub struct TelegraphLoginQrPage {
    #[template_child]
    pub picture: TemplateChild<gtk::Picture>,
    pub session: OnceCell<Session>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphLoginQrPage {
    const NAME: &'static str = "TelegraphLoginQrPage";
    type Type = super::TelegraphLoginQrPage;
    type ParentType = adw::NavigationPage;

    fn class_init(klass: &mut Self::Class) {
        TelegraphPrimaryMenuButton::ensure_type();
        klass.bind_template();
        klass.install_action(REFRESH_ACTION, None, |page, _, _| page.refresh());
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphLoginQrPage {}
impl WidgetImpl for TelegraphLoginQrPage {}
impl NavigationPageImpl for TelegraphLoginQrPage {}
