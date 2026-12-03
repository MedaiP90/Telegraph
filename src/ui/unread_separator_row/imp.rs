// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphUnreadSeparatorRow`.

use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/unread_separator_row.ui")]
pub struct TelegraphUnreadSeparatorRow;

#[glib::object_subclass]
impl ObjectSubclass for TelegraphUnreadSeparatorRow {
    const NAME: &'static str = "TelegraphUnreadSeparatorRow";
    type Type = super::TelegraphUnreadSeparatorRow;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphUnreadSeparatorRow {}
impl WidgetImpl for TelegraphUnreadSeparatorRow {}
impl BinImpl for TelegraphUnreadSeparatorRow {}
