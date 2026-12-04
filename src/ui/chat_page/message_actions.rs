// SPDX-License-Identifier: GPL-3.0-or-later

//! The `message` actions of the chat page. The target of a message command is its ID.

use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::prelude::*;
use gtk::{gio, glib};
use telegraph_core::{
    Client, ComposerDocument, DeleteOptions, Deletion, MessageContentData, MessageSender,
    Moderation, ModerationTarget, TranscriptLine, transcript,
};

use super::TelegraphChatPage;
use super::forward::forward;
use crate::session::{Chat, Message, summary_text};
use crate::ui::chat_row::clock_time;
use crate::ui::composer_input::set_clipboard;
use crate::ui::delete_dialog::confirm_delete;
use crate::ui::formatted_text::protected_content_message;
use crate::ui::message_menu::ACTION_GROUP;
use crate::ui::message_row::sender_name;
use crate::ui::request::run_on_runtime;

const COPY_SELECTION: &str = "copy-selection";
const CANCEL_SELECTION: &str = "cancel-selection";
const DELETE_SELECTION: &str = "delete-selection";
const FORWARD_SELECTION: &str = "forward-selection";

/// Adds the `message` actions to the page.
pub(super) fn install(page: &TelegraphChatPage) {
    let actions = gio::SimpleActionGroup::new();
    add_message_action(&actions, page, "reply", |page, message| {
        page.imp().reply_to_message(message);
    });
    add_message_action(&actions, page, "edit", |page, message| {
        page.imp().edit_message(message);
    });
    add_message_action(&actions, page, "select", toggle_selection);
    add_message_action(&actions, page, "forward", |page, message| {
        forward(page, std::slice::from_ref(message));
    });
    add_selection_action(&actions, page, FORWARD_SELECTION, |page| {
        forward(page, &page.imp().message_selection().messages());
    });
    add_message_action(&actions, page, "copy-text", copy_text);
    add_message_action(&actions, page, "copy-link", copy_link);
    add_message_action(&actions, page, "delete", |page, message| {
        delete(page, std::slice::from_ref(message));
    });
    add_selection_action(&actions, page, DELETE_SELECTION, |page| {
        delete(page, &page.imp().message_selection().messages());
    });
    add_selection_action(&actions, page, COPY_SELECTION, copy_selection);
    add_selection_action(&actions, page, CANCEL_SELECTION, |page| {
        page.imp().message_selection().clear();
    });
    page.insert_action_group(ACTION_GROUP, Some(&actions));
    enable_selection_actions(&actions, false);
    let selection = page.imp().message_selection();
    let weak_page = page.downgrade();
    selection.connect_changed(move |selection| {
        enable_selection_actions(&actions, !selection.is_empty());
        // Telegram does not forward protected content.
        let is_protected = weak_page
            .upgrade()
            .and_then(|page| page.chat())
            .is_some_and(|chat| chat.has_protected_content());
        enable_action(
            &actions,
            FORWARD_SELECTION,
            !selection.is_empty() && !is_protected,
        );
    });
}

/// A disabled action lets its key (Escape or Delete) go on.
fn enable_selection_actions(actions: &gio::SimpleActionGroup, enabled: bool) {
    for name in [
        COPY_SELECTION,
        CANCEL_SELECTION,
        DELETE_SELECTION,
        FORWARD_SELECTION,
    ] {
        enable_action(actions, name, enabled);
    }
}

fn enable_action(actions: &gio::SimpleActionGroup, name: &str, enabled: bool) {
    if let Some(action) = actions
        .lookup_action(name)
        .and_downcast::<gio::SimpleAction>()
    {
        action.set_enabled(enabled);
    }
}

/// Adds an action on one loaded message of the shown chat.
fn add_message_action(
    actions: &gio::SimpleActionGroup,
    page: &TelegraphChatPage,
    name: &str,
    run: fn(&TelegraphChatPage, &Message),
) {
    let action = gio::SimpleAction::new(name, Some(glib::VariantTy::INT64));
    action.connect_activate(glib::clone!(
        #[weak]
        page,
        move |_, target| {
            let message = target
                .and_then(glib::Variant::get::<i64>)
                .and_then(|id| page.imp().message(id));
            if let Some(message) = message {
                run(&page, &message);
            }
        }
    ));
    actions.add_action(&action);
}

fn add_selection_action(
    actions: &gio::SimpleActionGroup,
    page: &TelegraphChatPage,
    name: &str,
    run: fn(&TelegraphChatPage),
) {
    let action = gio::SimpleAction::new(name, None);
    action.connect_activate(glib::clone!(
        #[weak]
        page,
        move |_, _| run(&page)
    ));
    actions.add_action(&action);
}

fn toggle_selection(page: &TelegraphChatPage, message: &Message) {
    page.imp().message_selection().toggle(message);
}

/// Copies the text of one message with its formats.
fn copy_text(page: &TelegraphChatPage, message: &Message) {
    if is_blocked(page) {
        return;
    }
    if let MessageContentData::Text(text, _) = message.data().content {
        set_clipboard(
            &page.clipboard(),
            &ComposerDocument::from_formatted_text(&text),
        );
    }
}

fn copy_link(page: &TelegraphChatPage, message: &Message) {
    let Some(client) = page.imp().client() else {
        return;
    };
    let (chat_id, message_id) = (message.chat_id(), message.id());
    let request = async move { client.message_link(chat_id, message_id).await };
    glib::spawn_future_local(glib::clone!(
        #[weak]
        page,
        async move {
            match run_on_runtime(request).await {
                Ok(link) => {
                    page.clipboard().set_text(&link);
                    page.show_toast(&gettext("Link copied"));
                }
                Err(failure) => page.show_toast(&failure.message),
            }
        }
    ));
}

/// Copies the selected messages as one text and ends the selection mode.
fn copy_selection(page: &TelegraphChatPage) {
    if is_blocked(page) {
        return;
    }
    let selection = page.imp().message_selection();
    let lines: Vec<TranscriptLine> = selection.messages().iter().map(line).collect();
    page.clipboard().set_text(&transcript(&lines));
    selection.clear();
}

/// Asks the user to delete the messages, then deletes them.
fn delete(page: &TelegraphChatPage, messages: &[Message]) {
    let session = page.imp().session.borrow().clone();
    let (Some(session), Some(chat)) = (session, page.chat()) else {
        return;
    };
    let senders: Vec<MessageSender> = messages.iter().map(|m| m.data().sender).collect();
    // The choices of the user complete it.
    let deletion = Deletion {
        chat_id: chat.id(),
        message_ids: messages.iter().map(Message::id).collect(),
        revoke: false,
        target: ModerationTarget::of(chat.kind(), &senders, session.my_id()),
        moderation: Moderation::default(),
    };
    let client = session.client();
    let page = page.downgrade();
    glib::spawn_future_local(async move {
        let options = load_delete_options(&page, &chat, client.clone(), &deletion).await;
        let (Some(options), Some(page)) = (options, page.upgrade()) else {
            return;
        };
        let count = deletion.message_ids.len();
        let Some(choice) = confirm_delete(&page, &chat, count, options).await else {
            return;
        };
        // The user can leave the chat while the dialog is open.
        if page.chat().as_ref() == Some(&chat) {
            page.imp().message_selection().clear();
        }
        let deletion = Deletion {
            revoke: choice.revoke,
            moderation: choice.moderation,
            ..deletion
        };
        let request = async move { client.delete_messages(deletion).await };
        if let Err(failure) = run_on_runtime(request).await {
            page.show_toast(&failure.message);
        }
    });
}

/// Returns what the account can do with the messages. `None` if there is nothing to ask:
/// the page is gone or shows another chat, or a toast tells why.
async fn load_delete_options(
    page: &glib::WeakRef<TelegraphChatPage>,
    chat: &Chat,
    client: Client,
    deletion: &Deletion,
) -> Option<DeleteOptions> {
    let (chat_id, ids, target) = (
        deletion.chat_id,
        deletion.message_ids.clone(),
        deletion.target,
    );
    let request = async move { client.delete_options(chat_id, &ids, target).await };
    let result = run_on_runtime(request).await;
    let page = page.upgrade()?;
    if page.chat().as_ref() != Some(chat) {
        return None;
    }
    match result {
        Ok(Some(options)) => return Some(options),
        Ok(None) => page.show_toast(&gettext("You cannot delete these messages together")),
        Err(failure) => page.show_toast(&failure.message),
    }
    None
}

/// Tells the user if the chat does not let them copy.
fn is_blocked(page: &TelegraphChatPage) -> bool {
    let is_protected = page.chat().is_some_and(|chat| chat.has_protected_content());
    if is_protected {
        page.show_toast(&protected_content_message());
    }
    is_protected
}

fn line(message: &Message) -> TranscriptLine {
    let data = message.data();
    let text = match &data.content {
        MessageContentData::Text(text, _) => text.text.clone(),
        MessageContentData::Unsupported(summary) => summary_text(summary, data.is_outgoing),
    };
    TranscriptLine {
        time: clock_time(data.date),
        sender: message
            .sender()
            .map_or_else(String::new, |sender| sender_name(&sender)),
        text,
    }
}
