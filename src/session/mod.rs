// SPDX-License-Identifier: GPL-3.0-or-later

//! Model layer for accounts: one `Session` for each Telegram account.

mod authorization_state;
mod connection_state;
mod country;
mod error_message;
#[expect(clippy::module_inception, reason = "the layout of the task spec")]
mod session;
mod session_manager;

pub use authorization_state::AuthorizationState;
pub use connection_state::ConnectionState;
pub use country::{Country, default_country, load_countries, look_up_number};
pub use error_message::user_message;
pub use session::Session;
pub use session_manager::SessionManager;
