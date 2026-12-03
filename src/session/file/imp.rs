// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphFile`.

use std::cell::RefCell;

use gtk::glib;
use gtk::glib::prelude::*;
use gtk::glib::subclass::prelude::*;
use telegraph_core::FileData;

#[derive(Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::TelegraphFile)]
pub struct TelegraphFile {
    /// All properties read this value. `TelegraphFile::apply` replaces it.
    #[property(name = "id", type = i32, get = |imp: &Self| imp.data.borrow().id)]
    #[property(name = "size", type = i64, get = |imp: &Self| imp.data.borrow().size)]
    #[property(name = "downloaded-size", type = i64,
        get = |imp: &Self| imp.data.borrow().downloaded_size)]
    #[property(name = "local-path", type = String,
        get = |imp: &Self| imp.data.borrow().local_path.clone())]
    #[property(name = "is-downloading", type = bool,
        get = |imp: &Self| imp.data.borrow().is_downloading)]
    #[property(name = "is-completed", type = bool,
        get = |imp: &Self| imp.data.borrow().is_completed)]
    pub(super) data: RefCell<FileData>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphFile {
    const NAME: &'static str = "TelegraphFile";
    type Type = super::TelegraphFile;
}

#[glib::derived_properties]
impl ObjectImpl for TelegraphFile {}
