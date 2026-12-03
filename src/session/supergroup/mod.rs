// SPDX-License-Identifier: GPL-3.0-or-later

//! The `Supergroup` model item.

mod imp;

use gtk::glib;
use gtk::subclass::prelude::*;
use telegraph_core::SupergroupData;

use super::notify::notify_changed;

glib::wrapper! {
    /// A supergroup or a channel.
    pub struct Supergroup(ObjectSubclass<imp::Supergroup>);
}

impl Supergroup {
    /// Creates a supergroup from its data.
    pub fn new(data: SupergroupData) -> Self {
        let group: Self = glib::Object::new();
        group.imp().data.replace(data);
        group
    }

    /// Replaces the data and notifies the properties that changed.
    pub fn apply(&self, new: SupergroupData) {
        let old = self.imp().data.replace(new);
        let changes = {
            let new = self.imp().data.borrow();
            [
                ("id", old.id != new.id),
                ("usernames", old.usernames != new.usernames),
                ("is-channel", old.is_channel != new.is_channel),
                ("is-verified", old.is_verified != new.is_verified),
                ("is-scam", old.is_scam != new.is_scam),
                ("is-fake", old.is_fake != new.is_fake),
                ("member-count", old.member_count != new.member_count),
                ("status", old.status != new.status),
                ("is-forum", old.is_forum != new.is_forum),
            ]
        };
        notify_changed(self, &changes);
    }
}
