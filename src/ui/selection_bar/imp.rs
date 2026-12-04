// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphSelectionBar`.

use adw::subclass::prelude::*;
use gettextrs::ngettext;
use gtk::{CompositeTemplate, glib};

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/selection_bar.ui")]
pub struct TelegraphSelectionBar {
    #[template_child]
    title: TemplateChild<adw::WindowTitle>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphSelectionBar {
    const NAME: &'static str = "TelegraphSelectionBar";
    type Type = super::TelegraphSelectionBar;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphSelectionBar {}
impl WidgetImpl for TelegraphSelectionBar {}
impl BinImpl for TelegraphSelectionBar {}

impl TelegraphSelectionBar {
    pub(super) fn set_count(&self, count: usize) {
        let number = u32::try_from(count).unwrap_or(u32::MAX);
        self.title.set_title(
            &ngettext("{n} selected", "{n} selected", number).replace("{n}", &count.to_string()),
        );
    }
}
