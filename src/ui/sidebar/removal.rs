// SPDX-License-Identifier: GPL-3.0-or-later

//! The dialogs that confirm the removal of a chat.

use adw::prelude::*;
use gettextrs::gettext;

use crate::session::{Chat, ChatType, MemberStatus};
use crate::ui::chat_row::member_status;
use crate::ui::confirm_dialog::{confirm_dialog, is_confirmed};

/// What the user confirmed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Removal {
    /// Delete the history. `revoke` deletes it also for the other side.
    Delete { revoke: bool },
    /// Leave the group or channel. `remove` also takes it out of the chat list.
    Leave { remove: bool },
    /// Delete the group or channel for all members.
    DeleteForAll,
}

/// Asks to delete the chat. `None` if the user cancels.
pub(super) async fn confirm_delete(
    parent: &gtk::Widget,
    chat: &Chat,
    can_delete_for_all: bool,
) -> Option<Removal> {
    let title = chat.title();
    let is_person = matches!(chat.chat_type(), ChatType::Private | ChatType::Secret);
    let heading = if is_person {
        gettext("Delete chat with {name}?")
    } else {
        gettext("Delete {name}?")
    };
    let dialog = confirm_dialog(
        &heading.replace("{name}", &title),
        None,
        &gettext("_Delete"),
    );
    let revoke = (is_person && can_delete_for_all).then(|| {
        // The title goes in a check button, which reads `_` as a mnemonic.
        let name = title.replace('_', "__");
        check(&gettext("_Also delete for {name}").replace("{name}", &name))
    });
    if let Some(revoke) = &revoke {
        dialog.set_extra_child(Some(revoke));
    }
    is_confirmed(&dialog, parent)
        .await
        .then(|| Removal::Delete {
            revoke: revoke.is_some_and(|check| check.is_active()),
        })
}

/// Asks to leave the group or channel. `None` if the user cancels.
pub(super) async fn confirm_leave(
    parent: &gtk::Widget,
    chat: &Chat,
    can_delete_for_all: bool,
) -> Option<Removal> {
    let heading = gettext("Leave {title}?").replace("{title}", &chat.title());
    let dialog = confirm_dialog(&heading, None, &gettext("_Leave"));
    let choices = gtk::Box::new(gtk::Orientation::Vertical, 6);
    // Telegram keeps a basic group in the list after the account leaves it.
    let remove = (chat.chat_type() == ChatType::BasicGroup).then(|| {
        let remove = check(&gettext("Also _remove from the chat list"));
        remove.set_active(true);
        choices.append(&remove);
        remove
    });
    let is_owner = member_status(chat) == Some(MemberStatus::Creator);
    let for_all = (is_owner && can_delete_for_all).then(|| {
        let for_all = check(&gettext("Delete for all _members"));
        choices.append(&for_all);
        for_all
    });
    // A deleted group is also gone from the list, so the other choice has no effect.
    if let (Some(for_all), Some(remove)) = (&for_all, &remove) {
        for_all
            .bind_property("active", remove, "sensitive")
            .invert_boolean()
            .sync_create()
            .build();
    }
    if choices.first_child().is_some() {
        dialog.set_extra_child(Some(&choices));
    }
    if !is_confirmed(&dialog, parent).await {
        return None;
    }
    Some(if for_all.is_some_and(|check| check.is_active()) {
        Removal::DeleteForAll
    } else {
        Removal::Leave {
            remove: remove.is_some_and(|check| check.is_active()),
        }
    })
}

fn check(label: &str) -> gtk::CheckButton {
    let check = gtk::CheckButton::with_mnemonic(label);
    // A long name must not make the dialog wider than a narrow window.
    if let Some(label) = check.last_child().and_downcast::<gtk::Label>() {
        label.set_wrap(true);
        label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    }
    check
}
