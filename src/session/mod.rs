// SPDX-License-Identifier: GPL-3.0-or-later

//! Model layer for accounts: one `Session` for each Telegram account.

mod authorization_state;
mod basic_group;
mod chat;
mod chat_folder;
mod chat_list_model;
mod chat_store;
mod connection_state;
mod country;
mod error_message;
mod file;
mod i18n_action;
mod i18n_service;
mod i18n_summary;
mod local_time;
mod member_status;
mod message;
mod message_history;
mod message_preview;
mod notify;
mod secret_chat;
#[expect(clippy::module_inception, reason = "the layout of the task spec")]
mod session;
mod session_manager;
mod store;
mod supergroup;
mod texture_cache;
mod user;

pub use authorization_state::AuthorizationState;
pub use basic_group::BasicGroup;
pub use chat::{Chat, ChatType};
pub use chat_folder::{ChatFolder, update_folders};
pub use chat_list_model::ChatListModel;
pub use chat_store::ChatStore;
pub use connection_state::ConnectionState;
pub use country::{Country, default_country, load_countries, look_up_number};
pub use error_message::user_message;
pub use file::TelegraphFile;
pub use i18n_service::{Actor, service_text};
pub use i18n_summary::summary_text;
pub use local_time::local_instant;
pub use member_status::MemberStatus;
pub use message::{Message, MessageGroupPosition, Replied, Sponsored};
pub use message_history::{HistoryStore, MessageHistory};
pub use message_preview::MessagePreview;
pub use secret_chat::SecretChat;
pub use session::Session;
pub use session_manager::SessionManager;
pub use supergroup::Supergroup;
pub use user::{User, UserStatus, UserType};
