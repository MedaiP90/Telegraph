// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphDateSeparator`.

use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/date_separator.ui")]
pub struct TelegraphDateSeparator {
    #[template_child]
    pub(super) label: TemplateChild<gtk::Label>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphDateSeparator {
    const NAME: &'static str = "TelegraphDateSeparator";
    type Type = super::TelegraphDateSeparator;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphDateSeparator {}
impl WidgetImpl for TelegraphDateSeparator {}
impl BinImpl for TelegraphDateSeparator {}
