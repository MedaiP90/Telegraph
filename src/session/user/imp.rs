// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `User`.

use std::cell::RefCell;

use gtk::glib;
use gtk::glib::prelude::*;
use gtk::glib::subclass::prelude::*;
use telegraph_core::UserData;

use super::{UserStatus, UserType};

#[derive(Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::User)]
pub struct User {
    /// All properties read this value. `User::apply` replaces it.
    #[property(name = "id", type = i64, get = |imp: &Self| imp.data.borrow().id)]
    #[property(name = "first-name", type = String,
        get = |imp: &Self| imp.data.borrow().first_name.clone())]
    #[property(name = "last-name", type = String,
        get = |imp: &Self| imp.data.borrow().last_name.clone())]
    #[property(name = "usernames", type = glib::StrV, get = Self::usernames)]
    #[property(name = "phone-number", type = String,
        get = |imp: &Self| imp.data.borrow().phone_number.0.clone())]
    #[property(name = "status", type = UserStatus,
        get = |imp: &Self| UserStatus::from(imp.data.borrow().status),
        builder(UserStatus::default()))]
    #[property(name = "was-online", type = i64, get = |imp: &Self| imp.data.borrow().was_online)]
    #[property(name = "is-verified", type = bool,
        get = |imp: &Self| imp.data.borrow().is_verified)]
    #[property(name = "is-premium", type = bool, get = |imp: &Self| imp.data.borrow().is_premium)]
    #[property(name = "is-scam", type = bool, get = |imp: &Self| imp.data.borrow().is_scam)]
    #[property(name = "is-fake", type = bool, get = |imp: &Self| imp.data.borrow().is_fake)]
    #[property(name = "is-contact", type = bool, get = |imp: &Self| imp.data.borrow().is_contact)]
    #[property(name = "is-mutual-contact", type = bool,
        get = |imp: &Self| imp.data.borrow().is_mutual_contact)]
    // The spec name `type` is a Rust keyword, which the macro rejects.
    #[property(name = "user-type", type = UserType,
        get = |imp: &Self| UserType::from(imp.data.borrow().kind),
        builder(UserType::default()))]
    #[property(name = "profile-photo", type = i32,
        get = |imp: &Self| imp.data.borrow().profile_photo)]
    #[property(name = "accent-color-id", type = i32,
        get = |imp: &Self| imp.data.borrow().accent_color_id)]
    #[property(name = "emoji-status", type = i64,
        get = |imp: &Self| imp.data.borrow().emoji_status)]
    pub(super) data: RefCell<UserData>,
}

impl User {
    fn usernames(&self) -> glib::StrV {
        let data = self.data.borrow();
        data.usernames
            .iter()
            .map(|name| name.as_str().into())
            .collect()
    }
}

#[glib::object_subclass]
impl ObjectSubclass for User {
    const NAME: &'static str = "TelegraphUser";
    type Type = super::User;
}

#[glib::derived_properties]
impl ObjectImpl for User {}
