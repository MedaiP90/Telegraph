// SPDX-License-Identifier: GPL-3.0-or-later

//! The dialog that asks before an action that loses data.

use adw::prelude::*;
use gettextrs::gettext;
use gtk::glib;

const CANCEL: &str = "cancel";
const CONFIRM: &str = "confirm";

/// Creates a dialog with "Cancel" and a destructive button. "Cancel" is the default.
pub fn confirm_dialog(heading: &str, body: Option<&str>, confirm_label: &str) -> adw::AlertDialog {
    let dialog = adw::AlertDialog::new(Some(heading), body);
    dialog.add_responses(&[(CANCEL, &gettext("_Cancel")), (CONFIRM, confirm_label)]);
    dialog.set_response_appearance(CONFIRM, adw::ResponseAppearance::Destructive);
    dialog.set_default_response(Some(CANCEL));
    dialog.set_close_response(CANCEL);
    dialog
}

/// Shows a `confirm_dialog` over `parent`. Returns `true` if the user confirms.
pub async fn is_confirmed(dialog: &adw::AlertDialog, parent: &impl IsA<gtk::Widget>) -> bool {
    let response: glib::GString = dialog.clone().choose_future(Some(parent)).await;
    response == CONFIRM
}

/// Creates a check button for the extra child of a dialog.
pub fn wrapping_check(label: &str) -> gtk::CheckButton {
    let check = gtk::CheckButton::with_mnemonic(label);
    // A long name must not make the dialog wider than a narrow window.
    if let Some(label) = check.last_child().and_downcast::<gtk::Label>() {
        label.set_wrap(true);
        label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    }
    check
}
