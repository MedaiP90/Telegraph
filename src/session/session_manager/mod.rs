// SPDX-License-Identifier: GPL-3.0-or-later

//! The `SessionManager` type: the list of accounts of the application.

mod imp;

use gtk::glib::GStringPtr;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};
use telegraph_core::Runtime;

use super::Session;

/// `GSettings` key with the indexes of the known accounts.
const ACCOUNT_IDS_KEY: &str = "account-ids";

/// Index of the account that exists on the first start.
const FIRST_ACCOUNT_INDEX: u32 = 0;

glib::wrapper! {
    /// Owns one `Session` for each known account. The application owns the manager.
    pub struct SessionManager(ObjectSubclass<imp::SessionManager>);
}

impl SessionManager {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }

    /// Returns the sessions, in the order of the account list.
    pub fn sessions(&self) -> gio::ListStore {
        self.imp().sessions().clone()
    }

    /// Creates and starts one session for each account in the settings.
    ///
    /// The first start has no account: it creates account 0 and saves it.
    pub fn load(&self, settings: &gio::Settings) {
        let mut indexes = parse_account_ids(
            settings
                .strv(ACCOUNT_IDS_KEY)
                .iter()
                .map(GStringPtr::as_str),
        );
        if indexes.is_empty() {
            indexes.push(FIRST_ACCOUNT_INDEX);
            let ids = [FIRST_ACCOUNT_INDEX.to_string()];
            if let Err(error) = settings.set_strv(ACCOUNT_IDS_KEY, ids) {
                tracing::warn!("cannot save the account list: {error}");
            }
        }
        let sessions = self.imp().sessions();
        for index in indexes {
            let session = Session::new(index);
            session.start();
            sessions.append(&session);
        }
        self.imp()
            .set_active_session(sessions.item(0).and_downcast());
    }

    /// Applies the current `TDLib` log settings. They are global: one client is enough.
    pub fn apply_log_settings(&self) {
        let Some(session) = self.active_session() else {
            return;
        };
        let client = session.client();
        Runtime::global().spawn(async move {
            if let Err(error) = client.apply_log_settings().await {
                tracing::warn!("cannot set the TDLib log: {error}");
            }
        });
    }

    /// Closes all sessions and waits for them.
    pub async fn close_all(&self) {
        // ponytail: one after the other. Run them in parallel when the app has many accounts.
        let sessions: Vec<Session> = self.sessions().iter::<Session>().flatten().collect();
        for session in sessions {
            session.close().await;
        }
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Reads the account indexes. Text that is not an index and repeated indexes are skipped.
fn parse_account_ids<'a>(ids: impl IntoIterator<Item = &'a str>) -> Vec<u32> {
    let mut indexes = Vec::new();
    for id in ids {
        match id.parse::<u32>() {
            Ok(index) if !indexes.contains(&index) => indexes.push(index),
            Ok(_) => {}
            Err(_) => tracing::warn!("skipped the invalid account ID {id:?}"),
        }
    }
    indexes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_account_ids_keeps_order() {
        assert_eq!(parse_account_ids(["2", "0", "1"]), [2, 0, 1]);
    }

    #[test]
    fn parse_account_ids_skips_invalid_and_repeated_ids() {
        assert_eq!(parse_account_ids(["0", "x", "-1", "", "0", "3"]), [0, 3]);
    }

    #[test]
    fn parse_account_ids_returns_nothing_for_empty_list() {
        assert_eq!(parse_account_ids([]), Vec::<u32>::new());
    }
}
