// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `BasicGroup`.

use std::cell::RefCell;

use gtk::glib;
use gtk::glib::prelude::*;
use gtk::glib::subclass::prelude::*;
use telegraph_core::BasicGroupData;

use crate::session::MemberStatus;

#[derive(Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::BasicGroup)]
pub struct BasicGroup {
    #[property(name = "id", type = i64, get = |imp: &Self| imp.data.borrow().id)]
    #[property(name = "member-count", type = i32,
        get = |imp: &Self| imp.data.borrow().member_count)]
    #[property(name = "status", type = MemberStatus,
        get = |imp: &Self| MemberStatus::from(imp.data.borrow().status),
        builder(MemberStatus::default()))]
    pub(super) data: RefCell<BasicGroupData>,
}

#[glib::object_subclass]
impl ObjectSubclass for BasicGroup {
    const NAME: &'static str = "TelegraphBasicGroup";
    type Type = super::BasicGroup;
}

#[glib::derived_properties]
impl ObjectImpl for BasicGroup {}
