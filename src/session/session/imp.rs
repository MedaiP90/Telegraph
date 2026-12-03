// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `Session`.

use std::cell::{Cell, RefCell};
use std::fmt::Debug;
use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

use async_channel::Receiver;
use gtk::glib::prelude::*;
use gtk::glib::subclass::prelude::*;
use gtk::prelude::{ListModelExt, NetworkMonitorExt};
use gtk::{gio, glib};
use telegraph_core::tdlib::{Update, enums, types};
use telegraph_core::{
    ActionSender, AuthorizationState as AuthorizationData, AuthorizationStateKind, ChatActionKind,
    ChatListId, Client, CodeInfo, Error, FileData, MessageSender, Runtime, TdlibParameters,
};

use super::info_store::InfoStore;
use crate::config;
use crate::session::store::Store;
use crate::session::texture_cache::TextureCache;
use crate::session::{AuthorizationState, ChatStore, ConnectionState, TelegraphFile};

/// Directory of all accounts, below the data directory of the application.
const ACCOUNTS_DIR: &str = "accounts";

/// Language that `TDLib` gets when the system language is unknown.
const FALLBACK_LANGUAGE_CODE: &str = "en";

/// Permissions of the account directory: the database holds the login keys.
const ACCOUNT_DIR_MODE: u32 = 0o700;

/// Chats of the Main list that the session loads after the login.
// ponytail: one page only. M2-07 loads more on scroll.
const FIRST_CHATS_LIMIT: i32 = 50;

#[derive(Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::Session)]
pub struct Session {
    /// Position of the account. It names the account directory.
    #[property(get, construct_only)]
    index: Cell<u32>,
    #[property(get, builder(AuthorizationState::WaitParameters))]
    authorization_state: Cell<AuthorizationState>,
    /// Connection of the client to Telegram.
    #[property(get, builder(ConnectionState::default()))]
    connection_state: Cell<ConnectionState>,
    /// Replaced after `TDLib` closes the client, for example on log out.
    client: RefCell<Option<Client>>,
    /// The application closes the client: do not start a new one.
    is_closing: Cell<bool>,
    updates: RefCell<Option<Receiver<Update>>>,
    update_task: RefCell<Option<glib::JoinHandle<()>>>,
    /// The state with its data (code info, password hint, link).
    /// The login pages read it through getters.
    authorization_data: RefCell<Option<AuthorizationData>>,
    /// Users and groups of the account.
    pub(super) info: InfoStore,
    /// Chats and chat lists of the account.
    pub(super) chats: ChatStore,
    /// Files of the account.
    files: Store<TelegraphFile>,
    /// Decoded images of the files.
    pub(super) textures: TextureCache,
}

#[glib::object_subclass]
impl ObjectSubclass for Session {
    const NAME: &'static str = "TelegraphSession";
    type Type = super::Session;
}

#[glib::derived_properties]
impl ObjectImpl for Session {
    fn constructed(&self) {
        self.parent_constructed();
        self.start_client();
        self.watch_network();
    }
}

impl Session {
    pub(super) fn client(&self) -> Client {
        self.client
            .borrow()
            .clone()
            .expect("internal error: constructed creates the client")
    }

    /// Prevents a new client after the next `authorizationStateClosed`.
    pub(super) fn set_closing(&self) {
        self.is_closing.set(true);
    }

    /// Creates the account directory and a `TDLib` client that uses it.
    fn start_client(&self) {
        let data_dir = account_data_dir(self.index.get());
        if let Err(error) = create_account_dir(&data_dir) {
            // `TDLib` reports the problem again when it opens the database.
            tracing::warn!(
                account = self.index.get(),
                "cannot create the account directory: {error}"
            );
        }
        let (client, updates) = Client::start(data_dir);
        self.client.replace(Some(client));
        self.updates.replace(Some(updates));
        self.send_network_state(gio::NetworkMonitor::default().is_network_available());
    }

    /// Reports each network change to `TDLib` (D-041).
    fn watch_network(&self) {
        // The monitor lives as long as the process, so the handler holds a weak reference.
        gio::NetworkMonitor::default().connect_network_changed(glib::clone!(
            #[weak(rename_to = session)]
            self.obj(),
            move |_, available| session.imp().send_network_state(available)
        ));
    }

    fn send_network_state(&self, available: bool) {
        let client = self.client();
        let account = self.index.get();
        Runtime::global().spawn(async move {
            if let Err(error) = client.set_network_available(available).await {
                tracing::warn!(account, "cannot set the network type: {error}");
            }
        });
    }

    /// Replaces the closed client. A closed `TDLib` client accepts no more requests.
    fn restart_client(&self) {
        self.chats.clear();
        self.info.clear();
        self.files.clear();
        self.textures.clear();
        self.start_client();
        self.update_authorization_state(AuthorizationState::WaitParameters);
        self.obj().start();
    }

    /// Notifies also when the step is the same: its data can change, for example after a resend.
    fn update_authorization_state(&self, state: AuthorizationState) {
        self.authorization_state.set(state);
        self.obj().notify_authorization_state();
    }

    /// Returns the file of the ID. An unknown ID gives an empty file that `TDLib` data fills.
    pub(super) fn file(&self, id: i32) -> TelegraphFile {
        self.files.get_or_insert_with(i64::from(id), || {
            TelegraphFile::new(FileData {
                id,
                ..FileData::default()
            })
        })
    }

    pub(super) fn code_info(&self) -> Option<CodeInfo> {
        match &*self.authorization_data.borrow() {
            Some(AuthorizationData::WaitCode { info }) => Some(info.clone()),
            _ => None,
        }
    }

    pub(super) fn authorization_data(&self) -> Option<AuthorizationData> {
        self.authorization_data.borrow().clone()
    }

    pub(super) fn take_updates(&self) -> Option<Receiver<Update>> {
        self.updates.take()
    }

    pub(super) fn set_update_task(&self, task: glib::JoinHandle<()>) {
        self.update_task.replace(Some(task));
    }

    pub(super) fn take_update_task(&self) -> Option<glib::JoinHandle<()>> {
        self.update_task.take()
    }

    /// Applies one update on the main thread.
    pub(super) fn handle_update(&self, update: Update) {
        let Some(update) = self.info.handle_update(update) else {
            return;
        };
        let related_object = |kind| self.info.related_object(kind);
        let Some(update) = self.chats.handle_update(update, related_object) else {
            return;
        };
        match update {
            Update::File(change) => {
                let data = FileData::from(change.file);
                self.file(data.id).apply(data);
            }
            Update::ChatAction(change) => self.apply_chat_action(&change),
            Update::AuthorizationState(change) => {
                self.set_authorization_state(change.authorization_state);
            }
            Update::ConnectionState(change) => {
                let state = ConnectionState::from(change.state);
                // `Ready` comes after `TDLib` sends the pending updates.
                if state == ConnectionState::Ready {
                    self.info.log_counts();
                    tracing::debug!(
                        chats = self.chats.len(),
                        main_list = self.chats.list(ChatListId::Main).n_items(),
                        archive_list = self.chats.list(ChatListId::Archive).n_items(),
                        "chat store"
                    );
                }
                self.connection_state.set(state);
                self.obj().notify_connection_state();
            }
            other => {
                // Only the name is logged: the update can hold messages or user data.
                if tracing::enabled!(tracing::Level::TRACE) {
                    tracing::trace!(
                        account = self.index.get(),
                        update = variant_name(&other),
                        "ignored update"
                    );
                }
            }
        }
    }

    fn apply_chat_action(&self, change: &types::UpdateChatAction) {
        // An action of an unknown chat has no row to show it.
        let Some(chat) = self.chats.chat(change.chat_id) else {
            return;
        };
        let id = MessageSender::from(&change.sender_id);
        let sender = ActionSender {
            id,
            name: self.sender_name(id),
        };
        chat.apply_action(sender, ChatActionKind::from_tdlib(&change.action));
    }

    /// Returns the name of a member. Empty if `TDLib` did not send the user or chat.
    fn sender_name(&self, sender: MessageSender) -> String {
        match sender {
            MessageSender::User(id) => self.info.user(id).map(|user| user.short_name()),
            MessageSender::Chat(id) => self.chats.chat(id).map(|chat| chat.title()),
        }
        .unwrap_or_default()
    }

    fn set_authorization_state(&self, state: enums::AuthorizationState) {
        let data = AuthorizationData::from(state);
        let kind = data.kind();
        tracing::info!(
            account = self.index.get(),
            state = ?kind,
            "authorization state"
        );
        // The data goes first, so a handler of `notify` can read it.
        self.authorization_data.replace(Some(data));
        self.update_authorization_state(AuthorizationState::from(kind));
        match kind {
            AuthorizationStateKind::WaitParameters => self.send_tdlib_parameters(),
            AuthorizationStateKind::Ready => self.load_main_chats(),
            AuthorizationStateKind::Closed if !self.is_closing.get() => self.restart_client(),
            _ => {}
        }
    }

    /// Asks for the first chats of the Main list. They arrive as updates.
    fn load_main_chats(&self) {
        let client = self.client();
        let account = self.index.get();
        Runtime::global().spawn(async move {
            match client.load_chats(ChatListId::Main, FIRST_CHATS_LIMIT).await {
                // 404: the list has no more chats.
                Ok(()) | Err(Error::Tdlib { code: 404, .. }) => {}
                Err(error) => tracing::warn!(account, "cannot load the chats: {error}"),
            }
        });
    }

    /// Answers `authorizationStateWaitTdlibParameters` on the runtime.
    fn send_tdlib_parameters(&self) {
        let client = self.client();
        let parameters =
            TdlibParameters::new(client.data_dir(), &system_language_code(), config::VERSION);
        let account = self.index.get();
        glib::spawn_future_local(async move {
            let result = Runtime::global()
                .spawn(async move { client.set_tdlib_parameters(parameters).await })
                .await;
            match result {
                Ok(Ok(())) => {}
                Ok(Err(error)) => {
                    tracing::error!(account, "cannot set the TDLib parameters: {error}");
                }
                Err(error) => tracing::error!(account, "parameters task failed: {error}"),
            }
        });
    }
}

/// Returns `<user data dir>/<APP_ID>/accounts/<index>`. The development profile has its own ID.
fn account_data_dir(index: u32) -> PathBuf {
    glib::user_data_dir()
        .join(config::APP_ID)
        .join(ACCOUNTS_DIR)
        .join(index.to_string())
}

fn create_account_dir(path: &Path) -> std::io::Result<()> {
    DirBuilder::new()
        .recursive(true)
        .mode(ACCOUNT_DIR_MODE)
        .create(path)
}

/// Returns the language code of the first system language, for example `it` for `it_IT.UTF-8`.
fn system_language_code() -> String {
    let names = glib::language_names();
    language_code(names.first().map_or("", |name| name.as_str())).to_owned()
}

/// Cuts the territory, the encoding, and the modifier from a locale name.
fn language_code(locale: &str) -> &str {
    let code = locale.split(['_', '.', '@']).next().unwrap_or_default();
    match code {
        "" | "C" | "POSIX" => FALLBACK_LANGUAGE_CODE,
        _ => code,
    }
}

/// Returns the name of an enum variant from its `Debug` text, without the data.
fn variant_name(value: &impl Debug) -> String {
    let text = format!("{value:?}");
    let end = text.find(['(', ' ', '{']).unwrap_or(text.len());
    text[..end].to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_code_cuts_territory_and_encoding() {
        assert_eq!(language_code("it_IT.UTF-8"), "it");
        assert_eq!(language_code("de@euro"), "de");
        assert_eq!(language_code("fr"), "fr");
    }

    #[test]
    fn language_code_falls_back_for_neutral_locales() {
        for locale in ["", "C", "POSIX", "C.UTF-8"] {
            assert_eq!(
                language_code(locale),
                FALLBACK_LANGUAGE_CODE,
                "locale {locale:?}"
            );
        }
    }

    #[test]
    fn variant_name_drops_the_data() {
        #[derive(Debug)]
        #[expect(dead_code, reason = "the fields are only read through Debug")]
        enum Sample {
            Unit,
            Tuple(String),
            Record { _secret: u8 },
        }
        assert_eq!(variant_name(&Sample::Unit), "Unit");
        assert_eq!(variant_name(&Sample::Tuple("123".into())), "Tuple");
        assert_eq!(variant_name(&Sample::Record { _secret: 1 }), "Record");
    }
}
