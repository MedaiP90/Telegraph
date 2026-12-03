// SPDX-License-Identifier: GPL-3.0-or-later

//! The `chat` actions of the chat menus. Their target is the chat ID.

use adw::subclass::prelude::*;
use gettextrs::ngettext;
use gtk::prelude::*;
use gtk::{gio, glib};
use telegraph_core::{ChatListId, Client, Error};

use super::TelegraphSidebar;
use super::removal::{Removal, confirm_delete, confirm_leave};
use crate::session::{Chat, Session};
use crate::ui::chat_row::{ACTION_GROUP, ChatAction};
use crate::ui::request::{RequestFailure, run_on_runtime};

/// One change that `TDLib` must make to a chat.
#[derive(Clone, Copy, Debug)]
enum Change {
    SetPinned { list: ChatListId, is_pinned: bool },
    MarkRead { last_message_id: Option<i64> },
    MarkUnread,
    Mute { seconds: i32 },
    Move(ChatListId),
    Remove(Removal),
}

/// Adds the `chat` actions to the sidebar. A failure shows a toast.
pub(super) fn install(sidebar: &TelegraphSidebar, session: &Session) {
    let actions = gio::SimpleActionGroup::new();
    for command in ChatAction::ALL {
        let action = gio::SimpleAction::new(command.name(), Some(command.target_type()));
        action.connect_activate(glib::clone!(
            #[strong]
            session,
            #[weak]
            sidebar,
            move |_, target| {
                let Some((chat_id, seconds)) = target.and_then(read_target) else {
                    return;
                };
                let Some(chat) = session.chat(chat_id) else {
                    return;
                };
                let client = session.client();
                glib::spawn_future_local(async move {
                    run(&sidebar, client, &chat, command, seconds).await;
                });
            }
        ));
        actions.add_action(&action);
    }
    sidebar.insert_action_group(ACTION_GROUP, Some(&actions));
}

/// Returns the chat ID and the mute seconds of a target. The seconds are 0 without a mute.
fn read_target(target: &glib::Variant) -> Option<(i64, i32)> {
    target
        .get::<(i64, i32)>()
        .or_else(|| target.get::<i64>().map(|chat_id| (chat_id, 0)))
}

/// Does the command. The lists change when the updates arrive.
async fn run(
    sidebar: &TelegraphSidebar,
    client: Client,
    chat: &Chat,
    command: ChatAction,
    mute_seconds: i32,
) {
    let list = sidebar.imp().visible_list();
    let change = match command {
        ChatAction::Pin => Change::SetPinned {
            list,
            is_pinned: true,
        },
        ChatAction::Unpin => Change::SetPinned {
            list,
            is_pinned: false,
        },
        ChatAction::MarkRead => Change::MarkRead {
            last_message_id: chat.last_message().map(|preview| preview.0.id),
        },
        ChatAction::MarkUnread => Change::MarkUnread,
        ChatAction::Mute => Change::Mute {
            seconds: mute_seconds,
        },
        ChatAction::Unmute => Change::Mute { seconds: 0 },
        ChatAction::Archive => Change::Move(ChatListId::Archive),
        ChatAction::Unarchive => Change::Move(ChatListId::Main),
        ChatAction::Delete | ChatAction::Leave => {
            let Some(removal) = confirm(sidebar, client.clone(), chat, command).await else {
                return;
            };
            Change::Remove(removal)
        }
    };
    let chat_id = chat.id();
    let request_client = client.clone();
    let request = async move { send(&request_client, chat_id, change).await };
    if let Err(failure) = run_on_runtime(request).await {
        report(sidebar, client, change, failure).await;
    }
}

/// Asks the user to confirm a removal. `None` if the user cancels or a request fails.
async fn confirm(
    sidebar: &TelegraphSidebar,
    client: Client,
    chat: &Chat,
    command: ChatAction,
) -> Option<Removal> {
    let chat_id = chat.id();
    let request = async move { client.can_delete_chat_for_all(chat_id).await };
    let can_delete_for_all = match run_on_runtime(request).await {
        Ok(can_delete_for_all) => can_delete_for_all,
        Err(failure) => {
            sidebar.imp().show_toast(&failure.message);
            return None;
        }
    };
    let parent = sidebar.upcast_ref::<gtk::Widget>();
    if command == ChatAction::Leave {
        confirm_leave(parent, chat, can_delete_for_all).await
    } else {
        confirm_delete(parent, chat, can_delete_for_all).await
    }
}

async fn send(client: &Client, chat_id: i64, change: Change) -> telegraph_core::Result<()> {
    match change {
        Change::SetPinned { list, is_pinned } => {
            client.toggle_chat_is_pinned(list, chat_id, is_pinned).await
        }
        Change::MarkRead { last_message_id } => {
            client.mark_chat_as_read(chat_id, last_message_id).await
        }
        Change::MarkUnread => client.mark_chat_as_unread(chat_id).await,
        Change::Mute { seconds } => client.mute_chat(chat_id, seconds).await,
        Change::Move(list) => client.add_chat_to_list(chat_id, list).await,
        Change::Remove(Removal::Delete { revoke }) => {
            client.delete_chat_history(chat_id, revoke).await
        }
        Change::Remove(Removal::Leave { remove }) => {
            client.leave_chat(chat_id).await?;
            if remove {
                client.delete_chat_history(chat_id, false).await?;
            }
            Ok(())
        }
        Change::Remove(Removal::DeleteForAll) => client.delete_chat(chat_id).await,
    }
}

/// Shows why the change failed. A full pin list gets its maximum in the message.
async fn report(
    sidebar: &TelegraphSidebar,
    client: Client,
    change: Change,
    failure: RequestFailure,
) {
    let mut message = failure.message;
    if let (Change::SetPinned { list, .. }, Some(Error::TooManyPinnedChats)) =
        (change, failure.error)
    {
        let request = async move { client.pinned_chat_limit(list).await };
        if let Ok(limit) = run_on_runtime(request).await {
            message = pin_limit_message(limit);
        }
    }
    sidebar.imp().show_toast(&message);
}

fn pin_limit_message(limit: u32) -> String {
    ngettext(
        "You can pin up to {n} chat. Unpin a chat first.",
        "You can pin up to {n} chats. Unpin a chat first.",
        limit,
    )
    .replace("{n}", &limit.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_has_the_chat_and_the_mute_seconds() {
        assert_eq!(read_target(&7_i64.to_variant()), Some((7, 0)));
        assert_eq!(read_target(&(7_i64, 60).to_variant()), Some((7, 60)));
        assert_eq!(read_target(&"7".to_variant()), None);
    }

    #[test]
    fn pin_limit_message_names_the_limit() {
        assert!(pin_limit_message(5).contains(" 5 "));
    }
}
