// SPDX-License-Identifier: GPL-3.0-or-later

//! The dialog that asks before the account deletes messages.

use adw::prelude::*;
use gettextrs::{gettext, ngettext};
use telegraph_core::{DeleteOptions, DeleteReach, Moderation};

use crate::session::{Chat, ChatType};
use crate::ui::confirm_dialog::{confirm_dialog, is_confirmed, wrapping_check};

/// What the user confirmed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeleteChoice {
    /// Delete the messages for all people.
    pub revoke: bool,
    /// The selected actions against the sender.
    pub moderation: Moderation,
}

/// Asks over `parent` to delete `count` messages of the chat. `None` if the user cancels.
pub async fn confirm_delete(
    parent: &impl IsA<gtk::Widget>,
    chat: &Chat,
    count: usize,
    options: DeleteOptions,
) -> Option<DeleteChoice> {
    let number = u32::try_from(count).unwrap_or(u32::MAX);
    let heading = ngettext("Delete Message?", "Delete {n} Messages?", number)
        .replace("{n}", &count.to_string());
    let body = reach_text(options.reach, number);
    let dialog = confirm_dialog(&heading, body.as_deref(), &gettext("_Delete"));

    let checks = gtk::Box::new(gtk::Orientation::Vertical, 6);
    let add_check = |is_offered: bool, label: &str| {
        is_offered.then(|| {
            let check = wrapping_check(label);
            checks.append(&check);
            check
        })
    };
    let for_everyone = add_check(
        options.reach == DeleteReach::UserChoice,
        &for_everyone_label(chat),
    );
    let report_spam = add_check(options.moderation.report_spam, &gettext("_Report spam"));
    let ban = add_check(options.moderation.ban, &gettext("_Ban user"));
    let delete_all = add_check(
        options.moderation.delete_all,
        &gettext("Delete _all from user"),
    );
    if checks.first_child().is_some() {
        dialog.set_extra_child(Some(&checks));
    }

    if !is_confirmed(&dialog, parent).await {
        return None;
    }
    let is_active = |check: Option<gtk::CheckButton>| check.is_some_and(|check| check.is_active());
    Some(DeleteChoice {
        revoke: options.reach == DeleteReach::Everyone || is_active(for_everyone),
        moderation: Moderation {
            report_spam: is_active(report_spam),
            ban: is_active(ban),
            delete_all: is_active(delete_all),
        },
    })
}

/// Tells who loses the messages, if the user has no choice.
fn reach_text(reach: DeleteReach, number: u32) -> Option<String> {
    match reach {
        DeleteReach::UserChoice => None,
        DeleteReach::Everyone => Some(ngettext(
            "The message is deleted for everyone.",
            "The messages are deleted for everyone.",
            number,
        )),
        DeleteReach::OnlySelf => Some(ngettext(
            "The message is deleted only for you.",
            "The messages are deleted only for you.",
            number,
        )),
    }
}

fn for_everyone_label(chat: &Chat) -> String {
    match chat.chat_type() {
        ChatType::Private | ChatType::Secret => {
            // A check button reads `_` as a mnemonic.
            let name = chat.title().replace('_', "__");
            gettext("_Also delete for {name}").replace("{name}", &name)
        }
        ChatType::BasicGroup | ChatType::Supergroup | ChatType::Channel => {
            gettext("Delete _for everyone")
        }
    }
}
