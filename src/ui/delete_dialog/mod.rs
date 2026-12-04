// SPDX-License-Identifier: GPL-3.0-or-later

//! The dialog that asks before the account deletes a message.

use adw::prelude::*;
use gettextrs::gettext;
use telegraph_core::DeleteReach;

use crate::ui::confirm_dialog::{confirm_dialog, is_confirmed};

/// Asks over `parent` to delete one message.
///
/// Returns `None` if the user cancels. Else, the value tells if the deletion is for all
/// people.
// ponytail: one message only. Task M4-05 adds many messages and the admin options.
pub async fn confirm_delete(parent: &impl IsA<gtk::Widget>, reach: DeleteReach) -> Option<bool> {
    let body = match reach {
        DeleteReach::UserChoice => None,
        DeleteReach::Everyone => Some(gettext("The message is deleted for everyone.")),
        DeleteReach::OnlySelf => Some(gettext("The message is deleted only for you.")),
    };
    let dialog = confirm_dialog(
        &gettext("Delete Message?"),
        body.as_deref(),
        &gettext("_Delete"),
    );
    let for_everyone = (reach == DeleteReach::UserChoice).then(|| {
        let check = gtk::CheckButton::with_mnemonic(&gettext("_Also delete for everyone"));
        dialog.set_extra_child(Some(&check));
        check
    });

    if !is_confirmed(&dialog, parent).await {
        return None;
    }
    Some(for_everyone.map_or(reach == DeleteReach::Everyone, |check| check.is_active()))
}
