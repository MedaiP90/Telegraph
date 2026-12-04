// SPDX-License-Identifier: GPL-3.0-or-later

//! The `message` actions of the chat page. The target of a message command is its ID.

use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::prelude::*;
use gtk::{gio, glib};
use telegraph_core::{ComposerDocument, MessageContentData, TranscriptLine, transcript};

use super::TelegraphChatPage;
use crate::session::{Message, summary_text};
use crate::ui::chat_row::clock_time;
use crate::ui::composer_input::set_clipboard;
use crate::ui::formatted_text::protected_content_message;
use crate::ui::message_menu::ACTION_GROUP;
use crate::ui::message_row::sender_name;
use crate::ui::request::run_on_runtime;

const COPY_SELECTION: &str = "copy-selection";
const CANCEL_SELECTION: &str = "cancel-selection";

/// Adds the `message` actions to the page.
pub(super) fn install(page: &TelegraphChatPage) {
    let actions = gio::SimpleActionGroup::new();
    add_message_action(&actions, page, "edit", |page, message| {
        page.imp().edit_message(message);
    });
    add_message_action(&actions, page, "select", toggle_selection);
    add_message_action(&actions, page, "copy-text", copy_text);
    add_message_action(&actions, page, "copy-link", copy_link);
    add_selection_action(&actions, page, COPY_SELECTION, copy_selection);
    add_selection_action(&actions, page, CANCEL_SELECTION, |page| {
        page.imp().message_selection().clear();
    });
    page.insert_action_group(ACTION_GROUP, Some(&actions));
    enable_selection_actions(&actions, false);
    let selection = page.imp().message_selection();
    selection.connect_changed(move |selection| {
        enable_selection_actions(&actions, !selection.is_empty());
    });
}

/// A disabled `cancel-selection` lets the Escape key go on.
fn enable_selection_actions(actions: &gio::SimpleActionGroup, enabled: bool) {
    for name in [COPY_SELECTION, CANCEL_SELECTION] {
        if let Some(action) = actions
            .lookup_action(name)
            .and_downcast::<gio::SimpleAction>()
        {
            action.set_enabled(enabled);
        }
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
    if let MessageContentData::Text(text) = message.data().content {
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
        MessageContentData::Text(text) => text.text.clone(),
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
