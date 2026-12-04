// SPDX-License-Identifier: GPL-3.0-or-later

//! GTK-free core of Telegraph: `TDLib` client, runtime, and pure logic.

#![warn(missing_docs)]
#![cfg_attr(test, expect(clippy::unwrap_used, reason = "tests may unwrap"))]

pub mod authorization;
pub mod chat_action;
pub mod chat_actions;
pub mod chats;
pub mod client;
pub mod composer_document;
pub mod countries;
pub mod date_separator;
pub mod delete;
pub mod drafts;
pub mod error;
pub mod files;
pub mod forward;
pub mod grouping;
pub mod history;
pub mod link_preview;
pub mod log;
pub mod message_properties;
pub mod model;
pub mod parameters;
pub mod permissions;
pub mod proxy;
pub mod qr;
pub mod runtime;
pub mod send;
pub mod service;
pub mod sponsored;
pub mod status;
pub mod summary;
pub mod text;
pub mod time_format;

mod auth;
mod router;

#[cfg(test)]
mod credentials;

pub use authorization::{
    AuthorizationState, AuthorizationStateKind, CodeInfo, CodeKind, EmailReset, TermsOfService,
};
pub use chat_action::{ActionSender, ActionSummary, ChatActionKind, ChatActions};
pub use chats::{ChatListPaging, PageOutcome};
pub use client::Client;
pub use composer_document::{ComposerDocument, ComposerStyle, StyleRange};
pub use countries::{
    cursor_after_reformat, dial_code, flag_emoji, full_phone_number, is_plausible_phone_number,
    locale_region, national_part, normalize_phone_number, typed_part,
};
pub use date_separator::{DateLabel, date_label};
pub use delete::{DeleteOptions, DeleteReach, Deletion, Moderation, ModerationTarget};
pub use drafts::Draft;
pub use error::{Error, Result};
pub use files::FileData;
pub use forward::{Forward, ForwardOptions, Origin, forward_origin};
pub use grouping::{GroupPosition, group_position};
pub use history::{HISTORY_PAGE_LIMIT, HistoryPage, HistoryRange};
pub use link_preview::{Debounce, LinkPreviewData, PreviewMedia, PreviewSettings, link_urls};
pub use message_properties::{MenuItem, TranscriptLine, is_selectable, menu_items, transcript};
pub use model::chat::{
    BlockList, ChatData, ChatKind, MessagePreviewData, MessageSender, NotificationScope,
    NotificationSettings, SendState, photo_file_id, positions_by_list,
};
pub use model::chat_folder::{ChatFolderData, chat_folders};
pub use model::chat_list::{
    Change, ChatListId, ChatPosition, OrderDifference, SortedIds, order_difference, sort_key,
};
pub use model::group::{
    BasicGroupData, MemberStatus, Membership, SecretChatData, SecretChatState, SupergroupData,
};
pub use model::history_layout::{
    ItemLayout, LayoutContext, LayoutEntry, item_layout, layout_items,
};
pub use model::message::{MessageChange, MessageContentData, MessageData, message_change};
pub use model::user::{UserData, UserKind, UserStatus};
pub use parameters::TdlibParameters;
pub use permissions::{CanSend, NoSendReason, Peer, can_send};
pub use proxy::{AddedProxy, InvalidProxyField, Proxy, ProxyKind, is_valid_secret};
pub use qr::{QrMatrix, qr_matrix};
pub use runtime::Runtime;
pub use send::{ReplyTarget, TypingSignal, TypingThrottle, text_quote};
pub use service::{
    BotEvent, CallEvent, ChatEvent, ExpiredMedia, GiftEvent, MemberEvent, PaymentEvent, PostEvent,
    ServiceKind, TopicEvent, service_kind,
};
pub use sponsored::{
    SponsoredData, SponsoredMessages, SponsoredReport, opens_without_confirmation, public_username,
    sponsored_placements,
};
pub use status::{PeerStatus, SERVICE_NOTIFICATIONS_USER_ID, peer_status};
pub use summary::{CallKind, Summary, message_summary, visible_text};
pub use text::{Block, Link, LinkRange, Span, Style, plain_text, to_blocks, to_pango_markup};
pub use time_format::{LocalInstant, TimeStyle, time_style};

/// `TDLib` types that the application needs. The application crate does not depend on `tdlib-rs`.
pub mod tdlib {
    pub use tdlib_rs::enums::{self, Update};
    pub use tdlib_rs::types;
}
