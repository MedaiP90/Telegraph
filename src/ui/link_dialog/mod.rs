// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphLinkDialog` widget: asks for the address of a link.

mod imp;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::glib;

glib::wrapper! {
    /// Dialog with one entry for an address.
    pub struct TelegraphLinkDialog(ObjectSubclass<imp::TelegraphLinkDialog>)
        @extends adw::AlertDialog, adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl TelegraphLinkDialog {
    /// Shows the dialog over `parent`. The entry starts with `url`.
    ///
    /// Returns the new address without outer spaces, or `None` if the user cancels.
    pub async fn choose_url(parent: &impl IsA<gtk::Widget>, url: &str) -> Option<String> {
        let dialog: Self = glib::Object::new();
        let entry = dialog.imp().entry.get();
        entry.set_text(url);
        let response = dialog.clone().choose_future(Some(parent)).await;
        (response == "apply").then(|| entry.text().trim().to_owned())
    }
}
