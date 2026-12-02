// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphProxyDialog`.

use std::cell::RefCell;

use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};
use telegraph_core::AddedProxy;

use crate::ui::page_session::PageSession;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/proxy_dialog/proxy_dialog.ui")]
pub struct TelegraphProxyDialog {
    #[template_child]
    pub navigation_view: TemplateChild<adw::NavigationView>,
    #[template_child]
    pub toast_overlay: TemplateChild<adw::ToastOverlay>,
    #[template_child]
    pub proxy_group: TemplateChild<adw::PreferencesGroup>,
    pub session: PageSession,
    /// The proxies of the last load.
    pub proxies: RefCell<Vec<AddedProxy>>,
    /// The rows of the group, to remove them before the next load.
    pub rows: RefCell<Vec<adw::ActionRow>>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphProxyDialog {
    const NAME: &'static str = "TelegraphProxyDialog";
    type Type = super::TelegraphProxyDialog;
    type ParentType = adw::Dialog;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.bind_template_callbacks();
        klass.install_action("proxy.add", None, |dialog, _, _| dialog.show_add_page());
        klass.install_action(
            "proxy.edit",
            Some(glib::VariantTy::INT32),
            |dialog, _, id| {
                if let Some(id) = id.and_then(glib::Variant::get) {
                    dialog.show_edit_page(id);
                }
            },
        );
        klass.install_action(
            "proxy.delete",
            Some(glib::VariantTy::INT32),
            |dialog, _, id| {
                if let Some(id) = id.and_then(glib::Variant::get) {
                    dialog.delete(id);
                }
            },
        );
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[gtk::template_callbacks]
impl TelegraphProxyDialog {
    /// A closed form page can have changed the list.
    #[template_callback]
    fn on_page_popped(&self) {
        self.obj().load();
    }
}

impl ObjectImpl for TelegraphProxyDialog {}

impl WidgetImpl for TelegraphProxyDialog {}

impl AdwDialogImpl for TelegraphProxyDialog {}
