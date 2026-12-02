// SPDX-License-Identifier: GPL-3.0-or-later

//! The account that a login page or dialog works for.

use std::cell::OnceCell;

use crate::session::Session;

/// Holds the session of a login widget. The constructor of the widget sets it one time.
#[derive(Debug, Default)]
pub struct PageSession(OnceCell<Session>);

impl PageSession {
    /// Stores the session.
    ///
    /// # Panics
    ///
    /// Panics if the session is already set.
    pub fn set(&self, session: &Session) {
        self.0
            .set(session.clone())
            .expect("internal error: the session is set one time");
    }

    /// Returns the session.
    ///
    /// # Panics
    ///
    /// Panics if the constructor of the widget did not set the session.
    pub fn get(&self) -> &Session {
        self.0.get().expect("internal error: new sets the session")
    }
}
