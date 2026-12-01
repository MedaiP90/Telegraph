// SPDX-License-Identifier: GPL-3.0-or-later

//! GTK-free core of Telegraph: `TDLib` client, runtime, and pure logic.

#![warn(missing_docs)]

pub mod log;

/// Error type for all fallible operations of this crate.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {}

/// Result type of this crate. The error defaults to [`Error`].
pub type Result<T, E = Error> = std::result::Result<T, E>;
