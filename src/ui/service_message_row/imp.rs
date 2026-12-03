// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphServiceMessageRow`.

use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/service_message_row.ui")]
pub struct TelegraphServiceMessageRow {
    #[template_child]
    pub(super) label: TemplateChild<gtk::Label>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphServiceMessageRow {
    const NAME: &'static str = "TelegraphServiceMessageRow";
    type Type = super::TelegraphServiceMessageRow;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphServiceMessageRow {}
impl WidgetImpl for TelegraphServiceMessageRow {}
impl BinImpl for TelegraphServiceMessageRow {}
