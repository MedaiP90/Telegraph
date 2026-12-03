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

    /// Returns a copy of the data.
    pub fn data(&self) -> SupergroupData {
        self.imp().data.borrow().clone()
    }

    /// Replaces the data and notifies the properties that changed.
    ///
    /// A member count of 0 is unknown: it keeps the count that the full information gave.
    pub fn apply(&self, mut new: SupergroupData) {
        if new.member_count == 0 {
            new.member_count = self.member_count();
        }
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
                // Also tells the listeners that the permitted actions changed.
                (
                    "status",
                    old.status != new.status || old.membership != new.membership,
                ),
                ("is-forum", old.is_forum != new.is_forum),
            ]
        };
        notify_changed(self, &changes);
    }

    /// Replaces only the member count.
    pub fn set_member_count(&self, member_count: i32) {
        let mut data = self.imp().data.borrow().clone();
        data.member_count = member_count;
        self.apply(data);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_member_count_keeps_the_known_one() {
        let group = Supergroup::new(SupergroupData::default());
        group.set_member_count(5);
        group.apply(SupergroupData::default());
        assert_eq!(group.member_count(), 5);
    }
}
