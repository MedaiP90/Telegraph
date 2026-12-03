// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `Supergroup`.

use std::cell::RefCell;

use gtk::glib;
use gtk::glib::prelude::*;
use gtk::glib::subclass::prelude::*;
use telegraph_core::SupergroupData;

use crate::session::MemberStatus;

#[derive(Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::Supergroup)]
pub struct Supergroup {
    #[property(name = "id", type = i64, get = |imp: &Self| imp.data.borrow().id)]
    #[property(name = "usernames", type = glib::StrV, get = Self::usernames)]
    #[property(name = "is-channel", type = bool, get = |imp: &Self| imp.data.borrow().is_channel)]
    #[property(name = "is-verified", type = bool,
        get = |imp: &Self| imp.data.borrow().is_verified)]
    #[property(name = "is-scam", type = bool, get = |imp: &Self| imp.data.borrow().is_scam)]
    #[property(name = "is-fake", type = bool, get = |imp: &Self| imp.data.borrow().is_fake)]
    #[property(name = "member-count", type = i32,
        get = |imp: &Self| imp.data.borrow().member_count)]
    #[property(name = "status", type = MemberStatus,
        get = |imp: &Self| MemberStatus::from(imp.data.borrow().status),
        builder(MemberStatus::default()))]
    #[property(name = "is-forum", type = bool, get = |imp: &Self| imp.data.borrow().is_forum)]
    pub(super) data: RefCell<SupergroupData>,
}

impl Supergroup {
    fn usernames(&self) -> glib::StrV {
        let data = self.data.borrow();
        data.usernames
            .iter()
            .map(|name| name.as_str().into())
            .collect()
    }
}

#[glib::object_subclass]
impl ObjectSubclass for Supergroup {
    const NAME: &'static str = "TelegraphSupergroup";
    type Type = super::Supergroup;
}

#[glib::derived_properties]
impl ObjectImpl for Supergroup {}
