// SPDX-License-Identifier: GPL-3.0-or-later

//! The main window.

mod imp;

use std::time::Duration;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::{gio, glib};
use telegraph_core::ChatListId;

use crate::session::{AuthorizationState, Session};
use crate::ui::proxy_dialog::TelegraphProxyDialog;
use crate::ui::request::run_on_runtime;

/// Actions that need a logged in account. Only the development profile has the debug action.
const ACCOUNT_ACTIONS: [&str; 8] = [
    "log-out",
    "next-chat",
    "previous-chat",
    "show-folder",
    "open-username",
    "open-user",
    "open-chat",
    "debug-check-chat-list",
];

/// How long and how often to wait for a chat that `TDLib` announces.
const CHAT_WAIT: Duration = Duration::from_millis(100);
const CHAT_WAIT_TRIES: u32 = 10;

/// Response IDs of the log out dialog.
const CANCEL_RESPONSE: &str = "cancel";
const LOG_OUT_RESPONSE: &str = "log-out";

glib::wrapper! {
    /// The main application window. It restores and saves its size.
    pub struct TelegraphWindow(ObjectSubclass<imp::TelegraphWindow>)
        @extends adw::ApplicationWindow, gtk::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

impl TelegraphWindow {
    /// Creates a window for the application.
    pub fn new(app: &crate::application::TelegraphApplication) -> Self {
        glib::Object::builder().property("application", app).build()
    }

    /// Shows the login flow of the session, or the main view when it is logged in.
    pub fn bind_session(&self, session: &Session) {
        let imp = self.imp();
        imp.login_view.set_session(Some(session));
        imp.main_view.set_session(session);
        session
            .bind_property(
                "authorization-state",
                &*imp.main_stack,
                "visible-child-name",
            )
            .transform_to(|_, state: AuthorizationState| Some(stack_child(state).to_owned()))
            .sync_create()
            .build();
        session.connect_authorization_state_notify(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |session| window.apply_login_state(session)
        ));
        self.apply_login_state(session);
    }

    /// Enables the account actions. Without a login, no chat stays selected.
    fn apply_login_state(&self, session: &Session) {
        let logged_in = is_logged_in(session);
        self.set_account_actions_enabled(logged_in);
        if !logged_in {
            self.imp().main_view.reset();
        }
    }

    fn set_account_actions_enabled(&self, enabled: bool) {
        for name in ACCOUNT_ACTIONS {
            if let Some(action) = self.lookup_action(name).and_downcast::<gio::SimpleAction>() {
                action.set_enabled(enabled);
            }
        }
    }

    /// Asks the user, then logs out. The session starts a new client after `TDLib` closes.
    fn confirm_log_out(&self) {
        let Some(session) = self.imp().login_view.session() else {
            return;
        };
        let dialog = adw::AlertDialog::new(
            Some(&gettext("Log out of Telegraph?")),
            Some(&gettext(
                "Telegraph removes the data of this account from this device.",
            )),
        );
        dialog.add_responses(&[
            (CANCEL_RESPONSE, &gettext("_Cancel")),
            (LOG_OUT_RESPONSE, &gettext("Log _Out")),
        ]);
        dialog.set_response_appearance(LOG_OUT_RESPONSE, adw::ResponseAppearance::Destructive);
        dialog.set_default_response(Some(CANCEL_RESPONSE));
        dialog.set_close_response(CANCEL_RESPONSE);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = window)]
            self,
            async move {
                if dialog.choose_future(Some(&window)).await != LOG_OUT_RESPONSE {
                    return;
                }
                let client = session.client();
                if let Err(failure) = run_on_runtime(async move { client.log_out().await }).await {
                    let error = adw::AlertDialog::new(None, Some(&failure.message));
                    error.add_response(CANCEL_RESPONSE, &gettext("_Close"));
                    error.present(Some(&window));
                }
            }
        ));
    }

    /// Opens the chat that has the public username.
    fn open_username(&self, username: String) {
        let Some(session) = self.imp().login_view.session() else {
            return;
        };
        let client = session.client();
        self.open_found_chat(
            session,
            async move { client.search_public_chat(username).await },
        );
    }

    /// Opens the private chat with the user.
    fn open_user(&self, user_id: i64) {
        let Some(session) = self.imp().login_view.session() else {
            return;
        };
        let client = session.client();
        self.open_found_chat(
            session,
            async move { client.create_private_chat(user_id).await },
        );
    }

    /// Opens the chat with the identifier.
    fn open_chat_by_id(&self, chat_id: i64) {
        if let Some(session) = self.imp().login_view.session() {
            self.open_found_chat(session, std::future::ready(Ok(chat_id)));
        }
    }

    /// Selects the chat of the identifier that the request returns.
    fn open_found_chat(
        &self,
        session: Session,
        request: impl Future<Output = telegraph_core::Result<i64>> + Send + 'static,
    ) {
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = window)]
            self,
            async move {
                let main_view = &window.imp().main_view;
                let chat_id = match run_on_runtime(request).await {
                    Ok(chat_id) => chat_id,
                    Err(failure) => return main_view.show_toast(&failure.message),
                };
                // The update that adds the chat can arrive after the answer.
                for _ in 0..CHAT_WAIT_TRIES {
                    if let Some(chat) = session.chat(chat_id) {
                        return main_view.open_chat(&chat);
                    }
                    glib::timeout_future(CHAT_WAIT).await;
                }
                tracing::warn!("a requested chat did not arrive");
            }
        ));
    }

    /// Debug check of the Main chat list. The result goes to the log.
    fn check_chat_list(&self) {
        if let Some(session) = self.imp().login_view.session() {
            session
                .chat_list(ChatListId::Main)
                .check_order(session.client());
        }
    }

    /// Opens the proxy dialog for the account of the login view.
    fn show_proxy_settings(&self) {
        if let Some(session) = self.imp().login_view.session() {
            TelegraphProxyDialog::new(&session).present(Some(self));
        }
    }
}

fn is_logged_in(session: &Session) -> bool {
    session.authorization_state() == AuthorizationState::Ready
}

/// Returns the name of the window stack child that shows the state.
fn stack_child(state: AuthorizationState) -> &'static str {
    if state == AuthorizationState::Ready {
        "main"
    } else {
        "login"
    }
}
