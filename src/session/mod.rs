// SPDX-License-Identifier: GPL-3.0-or-later

//! Model layer for accounts: one `Session` for each Telegram account.

mod authorization_state;
#[cfg_attr(not(test), expect(dead_code, reason = "the login pages use it"))]
mod error_message;
#[expect(clippy::module_inception, reason = "the layout of the task spec")]
mod session;
mod session_manager;

pub use authorization_state::AuthorizationState;
pub use session::Session;
pub use session_manager::SessionManager;
