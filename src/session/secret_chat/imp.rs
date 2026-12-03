// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `SecretChat`.

use std::cell::RefCell;

use gtk::glib;
use gtk::glib::prelude::*;
use gtk::glib::subclass::prelude::*;
use telegraph_core::SecretChatData;

use super::SecretChatState;

#[derive(Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::SecretChat)]
pub struct SecretChat {
    #[property(name = "id", type = i32, get = |imp: &Self| imp.data.borrow().id)]
    #[property(name = "user-id", type = i64, get = |imp: &Self| imp.data.borrow().user_id)]
    #[property(name = "state", type = SecretChatState,
        get = |imp: &Self| SecretChatState::from(imp.data.borrow().state),
        builder(SecretChatState::default()))]
    #[property(name = "is-outbound", type = bool,
        get = |imp: &Self| imp.data.borrow().is_outbound)]
    pub(super) data: RefCell<SecretChatData>,
}

#[glib::object_subclass]
impl ObjectSubclass for SecretChat {
    const NAME: &'static str = "TelegraphSecretChat";
    type Type = super::SecretChat;
}

#[glib::derived_properties]
impl ObjectImpl for SecretChat {}
