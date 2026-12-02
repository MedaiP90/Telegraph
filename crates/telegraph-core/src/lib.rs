// SPDX-License-Identifier: GPL-3.0-or-later

//! GTK-free core of Telegraph: `TDLib` client, runtime, and pure logic.

#![warn(missing_docs)]
#![cfg_attr(test, expect(clippy::unwrap_used, reason = "tests may unwrap"))]

pub mod authorization;
pub mod client;
pub mod error;
pub mod log;
pub mod parameters;
pub mod runtime;

mod auth;
mod router;

#[cfg(test)]
mod credentials;

pub use authorization::{
    AuthorizationState, AuthorizationStateKind, CodeInfo, CodeKind, EmailReset, TermsOfService,
};
pub use client::Client;
pub use error::{Error, Result};
pub use parameters::TdlibParameters;
pub use runtime::Runtime;

/// `TDLib` types that the application needs. The application crate does not depend on `tdlib-rs`.
pub mod tdlib {
    pub use tdlib_rs::enums::{self, Update};
    pub use tdlib_rs::types;
}
