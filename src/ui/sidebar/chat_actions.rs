// SPDX-License-Identifier: GPL-3.0-or-later

//! The `chat` actions of the chat menus. Their parameter is the chat ID.

use gtk::prelude::*;
use gtk::{gio, glib};
use telegraph_core::ChatListId;

use crate::session::Session;
use crate::ui::request::run_on_runtime;

/// Each action and the list that it moves the chat to.
const MOVE_ACTIONS: [(&str, ChatListId); 2] = [
    ("archive", ChatListId::Archive),
    ("unarchive", ChatListId::Main),
];

/// Adds `chat.archive` and `chat.unarchive` to the widget. A failure shows a toast.
pub(super) fn install(
    widget: &impl IsA<gtk::Widget>,
    session: &Session,
    toast_overlay: &adw::ToastOverlay,
) {
    let actions = gio::SimpleActionGroup::new();
    for (name, list) in MOVE_ACTIONS {
        let action = gio::SimpleAction::new(name, Some(glib::VariantTy::INT64));
        action.connect_activate(glib::clone!(
            #[strong]
            session,
            #[weak]
            toast_overlay,
            move |_, parameter| {
                if let Some(chat_id) = parameter.and_then(glib::Variant::get::<i64>) {
                    move_chat(&session, chat_id, list, &toast_overlay);
                }
            }
        ));
        actions.add_action(&action);
    }
    widget.insert_action_group("chat", Some(&actions));
}

/// Asks `TDLib` to move the chat. The lists change when the updates arrive.
fn move_chat(session: &Session, chat_id: i64, list: ChatListId, toast_overlay: &adw::ToastOverlay) {
    let client = session.client();
    let toast_overlay = toast_overlay.downgrade();
    glib::spawn_future_local(async move {
        let request = async move { client.add_chat_to_list(chat_id, list).await };
        let Err(failure) = run_on_runtime(request).await else {
            return;
        };
        if let Some(toast_overlay) = toast_overlay.upgrade() {
            toast_overlay.add_toast(adw::Toast::new(&failure.message));
        }
    });
}
