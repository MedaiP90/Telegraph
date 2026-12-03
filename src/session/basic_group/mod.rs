// SPDX-License-Identifier: GPL-3.0-or-later

//! The `BasicGroup` model item.

mod imp;

use gtk::glib;
use gtk::subclass::prelude::*;
use telegraph_core::BasicGroupData;

use super::notify::notify_changed;

glib::wrapper! {
    /// A basic group: a small group without a username.
    pub struct BasicGroup(ObjectSubclass<imp::BasicGroup>);
}

impl BasicGroup {
    /// Creates a basic group from its data.
    pub fn new(data: BasicGroupData) -> Self {
        let group: Self = glib::Object::new();
        group.imp().data.replace(data);
        group
    }

    /// Returns a copy of the data.
    pub fn data(&self) -> BasicGroupData {
        self.imp().data.borrow().clone()
    }

    /// Replaces the data and notifies the properties that changed.
    pub fn apply(&self, new: BasicGroupData) {
        let old = self.imp().data.replace(new);
        let changes = {
            let new = self.imp().data.borrow();
            [
                ("id", old.id != new.id),
                ("member-count", old.member_count != new.member_count),
                // Also tells the listeners that the permitted actions changed.
                (
                    "status",
                    old.status != new.status || old.membership != new.membership,
                ),
            ]
        };
        notify_changed(self, &changes);
    }
}
