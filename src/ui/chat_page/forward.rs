// SPDX-License-Identifier: GPL-3.0-or-later

//! The forward of messages of the shown chat to other chats.

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::{gettext, ngettext};
use gtk::{gio, glib};
use telegraph_core::{Client, Forward, ForwardOptions};

use super::TelegraphChatPage;
use crate::session::{Chat, Message};
use crate::ui::chat_picker_dialog::{PickedChats, TelegraphChatPickerDialog};
use crate::ui::formatted_text::protected_content_message;
use crate::ui::request::run_on_runtime;

/// Name of the action group of the options in the dialog.
const OPTIONS_GROUP: &str = "forward";
const HIDE_SENDER: &str = "hide-sender";
const HIDE_CAPTIONS: &str = "hide-captions";

/// Asks for the target chats, then forwards the messages to them.
pub(super) fn forward(page: &TelegraphChatPage, messages: &[Message]) {
    let session = page.imp().session.borrow().clone();
    let (Some(session), Some(chat)) = (session, page.chat()) else {
        return;
    };
    if chat.has_protected_content() {
        page.show_toast(&protected_content_message());
        return;
    }
    let message_ids: Vec<i64> = messages.iter().map(Message::id).collect();
    let dialog = TelegraphChatPickerDialog::new(&session, &gettext("Forward To"));
    let options = option_actions();
    dialog.insert_action_group(OPTIONS_GROUP, Some(&options));
    dialog.set_options_menu(&options_menu());
    let client = session.client();
    dialog.connect_send(glib::clone!(
        #[weak]
        page,
        move |picked: PickedChats| {
            // The user can leave the chat while the dialog is open.
            if page.chat().as_ref() == Some(&chat) {
                page.imp().message_selection().clear();
            }
            let request = Forward {
                from_chat_id: chat.id(),
                message_ids: message_ids.clone(),
                comment: picked.comment,
                options: chosen_options(&options),
            };
            send(&page, client.clone(), picked.chats, request);
        }
    ));
    dialog.present(Some(page));
}

/// Forwards to one chat after the other. One target then opens. Many targets give a toast.
fn send(page: &TelegraphChatPage, client: Client, targets: Vec<Chat>, request: Forward) {
    let page = page.downgrade();
    glib::spawn_future_local(async move {
        let mut failure = None;
        let mut sent_to = Vec::new();
        for target in &targets {
            let (client, chat_id, request) = (client.clone(), target.id(), request.clone());
            let result = run_on_runtime(async move { client.forward(chat_id, &request).await });
            match result.await {
                Ok(is_complete) => {
                    sent_to.push(chat_id);
                    if !is_complete {
                        failure = Some(gettext("Some messages could not be forwarded"));
                    }
                }
                Err(error) => failure = Some(error.message),
            }
        }
        let Some(page) = page.upgrade() else {
            return;
        };
        if let (1, Some(chat_id)) = (targets.len(), sent_to.first()) {
            open_chat(&page, *chat_id);
        }
        match failure {
            Some(message) => page.show_toast(&message),
            None if targets.len() > 1 => page.show_toast(&forwarded_text(targets.len())),
            None => {}
        }
    });
}

fn open_chat(page: &TelegraphChatPage, chat_id: i64) {
    let target = chat_id.to_variant();
    if let Err(error) = WidgetExt::activate_action(page, "win.open-chat", Some(&target)) {
        tracing::debug!("cannot open the chat: {error}");
    }
}

fn forwarded_text(chats: usize) -> String {
    let number = u32::try_from(chats).unwrap_or(u32::MAX);
    ngettext("Forwarded to {n} chat", "Forwarded to {n} chats", number)
        .replace("{n}", &chats.to_string())
}

fn options_menu() -> gio::Menu {
    let menu = gio::Menu::new();
    let items = [
        (gettext("Hide _Sender Name"), HIDE_SENDER),
        (gettext("Hide _Captions"), HIDE_CAPTIONS),
    ];
    for (label, action) in items {
        menu.append(Some(&label), Some(&format!("{OPTIONS_GROUP}.{action}")));
    }
    menu
}

/// Creates the two toggles. Hidden captions also hide the sender, as `TDLib` only
/// removes captions from copies.
fn option_actions() -> gio::SimpleActionGroup {
    let group = gio::SimpleActionGroup::new();
    let sender = toggle_action(HIDE_SENDER);
    let captions = toggle_action(HIDE_CAPTIONS);
    // Weak, because the two actions change each other.
    sender.connect_change_state(glib::clone!(
        #[weak]
        captions,
        move |action, state| {
            let Some(state) = state else { return };
            action.set_state(state);
            if state.get::<bool>() == Some(false) {
                captions.set_state(&false.to_variant());
            }
        }
    ));
    captions.connect_change_state(glib::clone!(
        #[weak]
        sender,
        move |action, state| {
            let Some(state) = state else { return };
            action.set_state(state);
            if state.get::<bool>() == Some(true) {
                sender.set_state(&true.to_variant());
            }
        }
    ));
    group.add_action(&sender);
    group.add_action(&captions);
    group
}

fn toggle_action(name: &str) -> gio::SimpleAction {
    gio::SimpleAction::new_stateful(name, None, &false.to_variant())
}

fn chosen_options(actions: &gio::SimpleActionGroup) -> ForwardOptions {
    let is_on = |name: &str| {
        actions
            .action_state(name)
            .and_then(|state| state.get::<bool>())
            == Some(true)
    };
    ForwardOptions {
        hide_sender: is_on(HIDE_SENDER),
        hide_captions: is_on(HIDE_CAPTIONS),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_captions_also_hide_the_sender() {
        let actions = option_actions();
        actions.activate_action(HIDE_CAPTIONS, None);
        let options = chosen_options(&actions);
        assert!(options.hide_sender && options.hide_captions);
        actions.activate_action(HIDE_SENDER, None);
        assert_eq!(chosen_options(&actions), ForwardOptions::default());
    }
}
