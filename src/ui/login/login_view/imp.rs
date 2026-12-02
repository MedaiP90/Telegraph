// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphLoginView`.

use std::cell::RefCell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

use crate::session::Session;
use crate::ui::connection_banner::bind_connection_banner;

#[derive(CompositeTemplate, Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::TelegraphLoginView)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/login/login_view.ui")]
pub struct TelegraphLoginView {
    #[template_child]
    pub connection_banner: TemplateChild<adw::Banner>,
    #[template_child]
    pub toast_overlay: TemplateChild<adw::ToastOverlay>,
    #[template_child]
    pub navigation_view: TemplateChild<adw::NavigationView>,
    /// The account that logs in.
    #[property(get, set = Self::set_session, nullable)]
    session: RefCell<Option<Session>>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphLoginView {
    const NAME: &'static str = "TelegraphLoginView";
    type Type = super::TelegraphLoginView;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.bind_template_callbacks();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[gtk::template_callbacks]
impl TelegraphLoginView {
    /// Only the user pops pages: the routing replaces or pushes them.
    #[template_callback]
    fn on_page_popped(&self) {
        self.obj().restart_login();
    }
}

#[glib::derived_properties]
impl ObjectImpl for TelegraphLoginView {}

impl WidgetImpl for TelegraphLoginView {}
impl BinImpl for TelegraphLoginView {}

impl TelegraphLoginView {
    // ponytail: the handler of an old session stays. M10 (account switcher) must disconnect it.
    fn set_session(&self, session: Option<Session>) {
        if let Some(session) = &session {
            bind_connection_banner(&self.connection_banner, session);
            session.connect_authorization_state_notify(glib::clone!(
                #[weak(rename_to = view)]
                self.obj(),
                move |_| {
                    view.route();
                    view.refresh_page();
                }
            ));
        }
        self.session.replace(session);
        self.obj().route();
    }
}
