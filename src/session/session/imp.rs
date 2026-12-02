// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `Session`.

use std::cell::{Cell, OnceCell, RefCell};
use std::fmt::Debug;
use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

use async_channel::Receiver;
use gtk::glib;
use gtk::glib::prelude::*;
use gtk::glib::subclass::prelude::*;
use telegraph_core::tdlib::{Update, enums};
use telegraph_core::{
    AuthorizationState as AuthorizationData, AuthorizationStateKind, Client, Runtime,
    TdlibParameters,
};

use crate::config;
use crate::session::AuthorizationState;

/// Directory of all accounts, below the data directory of the application.
const ACCOUNTS_DIR: &str = "accounts";

/// Language that `TDLib` gets when the system language is unknown.
const FALLBACK_LANGUAGE_CODE: &str = "en";

/// Permissions of the account directory: the database holds the login keys.
const ACCOUNT_DIR_MODE: u32 = 0o700;

#[derive(Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::Session)]
pub struct Session {
    /// Position of the account. It names the account directory.
    #[property(get, construct_only)]
    index: Cell<u32>,
    #[property(get, builder(AuthorizationState::WaitParameters))]
    authorization_state: Cell<AuthorizationState>,
    client: OnceCell<Client>,
    updates: RefCell<Option<Receiver<Update>>>,
    update_task: RefCell<Option<glib::JoinHandle<()>>>,
    /// The state with its data (code info, password hint, link).
    /// M1 reads it through getters.
    authorization_data: RefCell<Option<AuthorizationData>>,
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
        let data_dir = account_data_dir(self.index.get());
        if let Err(error) = create_account_dir(&data_dir) {
            // `TDLib` reports the problem again when it opens the database.
            tracing::warn!(
                account = self.index.get(),
                "cannot create the account directory: {error}"
            );
        }
        let (client, updates) = Client::start(data_dir);
        self.client
            .set(client)
            .expect("constructed runs once per session");
        self.updates.replace(Some(updates));
    }
}

impl Session {
    pub(super) fn client(&self) -> &Client {
        self.client
            .get()
            .expect("internal error: constructed creates the client")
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
        match update {
            Update::AuthorizationState(change) => {
                self.set_authorization_state(change.authorization_state);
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
        let state = AuthorizationState::from(kind);
        if self.authorization_state.replace(state) != state {
            self.obj().notify_authorization_state();
        }
        if kind == AuthorizationStateKind::WaitParameters {
            self.send_tdlib_parameters();
        }
    }

    /// Answers `authorizationStateWaitTdlibParameters` on the runtime.
    fn send_tdlib_parameters(&self) {
        let client = self.client().clone();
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
