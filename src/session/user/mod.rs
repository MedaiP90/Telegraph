// SPDX-License-Identifier: GPL-3.0-or-later

//! The `User` model item and its `GObject` enums.

mod imp;

use gettextrs::gettext;
use gtk::glib;
use gtk::subclass::prelude::*;
use telegraph_core::{PeerStatus, UserData, UserKind, UserStatus as StatusData, peer_status};

use super::notify::notify_changed;

/// When a user was online. The property `was-online` has the time of `Offline`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, glib::Enum)]
#[enum_type(name = "TelegraphUserStatus")]
pub enum UserStatus {
    #[default]
    Empty,
    Online,
    Offline,
    Recently,
    LastWeek,
    LastMonth,
}

/// Kind of a user account.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, glib::Enum)]
#[enum_type(name = "TelegraphUserType")]
pub enum UserType {
    Regular,
    Bot,
    Deleted,
    #[default]
    Unknown,
}

impl From<StatusData> for UserStatus {
    fn from(status: StatusData) -> Self {
        match status {
            StatusData::Empty => Self::Empty,
            StatusData::Online => Self::Online,
            StatusData::Offline => Self::Offline,
            StatusData::Recently => Self::Recently,
            StatusData::LastWeek => Self::LastWeek,
            StatusData::LastMonth => Self::LastMonth,
        }
    }
}

impl From<UserKind> for UserType {
    fn from(kind: UserKind) -> Self {
        match kind {
            UserKind::Regular => Self::Regular,
            UserKind::Bot => Self::Bot,
            UserKind::Deleted => Self::Deleted,
            UserKind::Unknown => Self::Unknown,
        }
    }
}

glib::wrapper! {
    /// A Telegram user.
    pub struct User(ObjectSubclass<imp::User>);
}

impl User {
    /// Creates a user from its data.
    pub fn new(data: UserData) -> Self {
        let user: Self = glib::Object::new();
        user.imp().data.replace(data);
        user
    }

    /// Replaces the data and notifies the properties that changed.
    pub fn apply(&self, new: UserData) {
        let old = self.imp().data.replace(new);
        // The borrow ends before the handlers run.
        let changes = {
            let new = self.imp().data.borrow();
            [
                ("id", old.id != new.id),
                ("first-name", old.first_name != new.first_name),
                ("last-name", old.last_name != new.last_name),
                ("usernames", old.usernames != new.usernames),
                ("phone-number", old.phone_number != new.phone_number),
                ("status", old.status != new.status),
                ("was-online", old.was_online != new.was_online),
                ("is-verified", old.is_verified != new.is_verified),
                ("is-premium", old.is_premium != new.is_premium),
                ("is-scam", old.is_scam != new.is_scam),
                ("is-fake", old.is_fake != new.is_fake),
                ("is-contact", old.is_contact != new.is_contact),
                (
                    "is-mutual-contact",
                    old.is_mutual_contact != new.is_mutual_contact,
                ),
                ("user-type", old.kind != new.kind),
                ("profile-photo", old.profile_photo != new.profile_photo),
                (
                    "accent-color-id",
                    old.accent_color_id != new.accent_color_id,
                ),
                ("emoji-status", old.emoji_status != new.emoji_status),
            ]
        };
        notify_changed(self, &changes);
    }

    /// Replaces only the online status. `was_online` is 0 unless the user is offline.
    pub fn apply_status(&self, status: StatusData, was_online: i64) {
        let mut data = self.imp().data.borrow().clone();
        data.status = status;
        data.was_online = was_online;
        self.apply(data);
    }

    /// Returns the kind of the account, as the core crate knows it.
    pub fn kind(&self) -> UserKind {
        self.imp().data.borrow().kind
    }

    /// Returns the kind of status to show for the user.
    pub fn peer_status(&self) -> PeerStatus {
        let data = self.imp().data.borrow();
        peer_status(data.id, data.kind, data.status, data.was_online)
    }

    /// Returns the name to show for the user. Empty if the user is not known.
    pub fn display_name(&self) -> String {
        let data = self.imp().data.borrow();
        if data.kind == UserKind::Deleted {
            return gettext("Deleted Account");
        }
        data.full_name()
    }

    /// Returns the name to show for the user as a member of a group.
    pub fn short_name(&self) -> String {
        if self.user_type() == UserType::Deleted {
            gettext("Deleted Account")
        } else {
            self.first_name()
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gtk::prelude::*;

    use super::*;

    fn ada() -> UserData {
        UserData {
            id: 7,
            first_name: "Ada".to_owned(),
            kind: UserKind::Regular,
            ..UserData::default()
        }
    }

    /// Returns the list that gets the name of each notified property.
    fn record_notifications(user: &User) -> Rc<RefCell<Vec<String>>> {
        let names = Rc::new(RefCell::new(Vec::new()));
        let list = Rc::clone(&names);
        user.connect_notify_local(None, move |_, property| {
            list.borrow_mut().push(property.name().to_owned());
        });
        names
    }

    /// `GLib` does not promise an order for frozen notifications.
    fn sorted(names: &RefCell<Vec<String>>) -> Vec<String> {
        let mut names = names.borrow().clone();
        names.sort();
        names
    }

    #[test]
    fn apply_updates_and_notifies_only_changed_properties() {
        let user = User::new(ada());
        let names = record_notifications(&user);

        user.apply(ada());
        assert!(names.borrow().is_empty());

        user.apply(UserData {
            last_name: "Test".to_owned(),
            is_premium: true,
            ..ada()
        });
        assert_eq!(sorted(&names), ["is-premium", "last-name"]);
        assert_eq!(user.last_name(), "Test");
        assert!(user.is_premium());
        assert_eq!(user.display_name(), "Ada Test");
    }

    #[test]
    fn apply_status_changes_only_the_status() {
        let user = User::new(ada());
        let names = record_notifications(&user);

        user.apply_status(StatusData::Offline, 100);

        assert_eq!(sorted(&names), ["status", "was-online"]);
        assert_eq!(user.status(), UserStatus::Offline);
        assert_eq!(user.was_online(), 100);
        assert_eq!(user.first_name(), "Ada");
    }

    #[test]
    fn every_property_is_readable() {
        let user = User::new(ada());
        for property in user.list_properties() {
            let _ = user.property_value(property.name());
        }
    }
}
