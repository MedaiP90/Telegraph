// SPDX-License-Identifier: GPL-3.0-or-later

//! The member status as a `GObject` enum, so that it can be a property.

use gtk::glib;
use telegraph_core::MemberStatus as Data;

/// Status of the current user in a group or channel.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, glib::Enum)]
#[enum_type(name = "TelegraphMemberStatus")]
pub enum MemberStatus {
    Creator,
    Administrator,
    Member,
    Restricted,
    #[default]
    Left,
    Banned,
}

impl From<Data> for MemberStatus {
    fn from(status: Data) -> Self {
        match status {
            Data::Creator => Self::Creator,
            Data::Administrator => Self::Administrator,
            Data::Member => Self::Member,
            Data::Restricted => Self::Restricted,
            Data::Left => Self::Left,
            Data::Banned => Self::Banned,
        }
    }
}
