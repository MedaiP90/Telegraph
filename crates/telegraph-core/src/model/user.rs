// SPDX-License-Identifier: GPL-3.0-or-later

//! The data of a user, converted from the `TDLib` types.

use tdlib_rs::{enums, types};

use crate::log::Redacted;

/// The data of one user. IDs that are 0 mean "none".
#[derive(Clone, Debug, Default, Eq, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent flags of the TDLib user"
)]
pub struct UserData {
    /// User identifier.
    pub id: i64,
    /// First name.
    pub first_name: String,
    /// Last name. Can be empty.
    pub last_name: String,
    /// Active usernames. The first one is the primary username.
    pub usernames: Vec<String>,
    /// Phone number without `+`. Empty if it is not visible.
    pub phone_number: Redacted<String>,
    /// Online status.
    pub status: UserStatus,
    /// Time of the last visit as a Unix timestamp. 0 unless `status` is offline.
    pub was_online: i64,
    /// Telegram verified the user.
    pub is_verified: bool,
    /// The user has Telegram Premium.
    pub is_premium: bool,
    /// Many users reported this user as a scam.
    pub is_scam: bool,
    /// Many users reported this user as a fake account.
    pub is_fake: bool,
    /// The user is in the contacts of the account.
    pub is_contact: bool,
    /// The account and the user have each other in their contacts.
    pub is_mutual_contact: bool,
    /// Kind of account.
    pub kind: UserKind,
    /// File identifier of the small profile photo.
    pub profile_photo: i32,
    /// Identifier of the accent color.
    pub accent_color_id: i32,
    /// Custom emoji identifier of the emoji status.
    pub emoji_status: i64,
}

/// When the user was online.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum UserStatus {
    /// Never online, or the status is unknown.
    #[default]
    Empty,
    /// Online now.
    Online,
    /// Offline. The time of the last visit is known.
    Offline,
    /// The user hides the time: they were online recently.
    Recently,
    /// The user hides the time: they were online in the last week.
    LastWeek,
    /// The user hides the time: they were online in the last month.
    LastMonth,
}

/// Kind of a user account.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum UserKind {
    /// A person.
    Regular,
    /// A bot.
    Bot,
    /// A deleted account.
    Deleted,
    /// No information is available.
    #[default]
    Unknown,
}

impl UserStatus {
    /// Returns the status and the time of the last visit (0 if unknown).
    #[must_use]
    pub fn from_tdlib(status: &enums::UserStatus) -> (Self, i64) {
        match status {
            enums::UserStatus::Empty => (Self::Empty, 0),
            enums::UserStatus::Online(_) => (Self::Online, 0),
            enums::UserStatus::Offline(offline) => (Self::Offline, i64::from(offline.was_online)),
            enums::UserStatus::Recently(_) => (Self::Recently, 0),
            enums::UserStatus::LastWeek(_) => (Self::LastWeek, 0),
            enums::UserStatus::LastMonth(_) => (Self::LastMonth, 0),
        }
    }
}

impl From<&enums::UserType> for UserKind {
    fn from(kind: &enums::UserType) -> Self {
        match kind {
            enums::UserType::Regular => Self::Regular,
            enums::UserType::Bot(_) => Self::Bot,
            enums::UserType::Deleted => Self::Deleted,
            enums::UserType::Unknown => Self::Unknown,
        }
    }
}

impl From<types::User> for UserData {
    fn from(user: types::User) -> Self {
        let (status, was_online) = UserStatus::from_tdlib(&user.status);
        let verification = user.verification_status.unwrap_or_default();
        Self {
            id: user.id,
            first_name: user.first_name,
            last_name: user.last_name,
            usernames: active_usernames(user.usernames),
            phone_number: Redacted(user.phone_number),
            status,
            was_online,
            is_verified: verification.is_verified,
            is_premium: user.is_premium,
            is_scam: verification.is_scam,
            is_fake: verification.is_fake,
            is_contact: user.is_contact,
            is_mutual_contact: user.is_mutual_contact,
            kind: UserKind::from(&user.r#type),
            profile_photo: user.profile_photo.map_or(0, |photo| photo.small.id),
            accent_color_id: user.accent_color_id,
            emoji_status: user.emoji_status.map_or(0, custom_emoji_id),
        }
    }
}

impl UserData {
    /// Returns the first and last name. Empty if the user has no name.
    #[must_use]
    pub fn full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
            .trim()
            .to_owned()
    }
}

pub(super) fn active_usernames(usernames: Option<types::Usernames>) -> Vec<String> {
    usernames.map_or_else(Vec::new, |usernames| usernames.active_usernames)
}

/// An upgraded gift shows its model emoji.
fn custom_emoji_id(status: types::EmojiStatus) -> i64 {
    match status.r#type {
        enums::EmojiStatusType::CustomEmoji(emoji) => emoji.custom_emoji_id,
        enums::EmojiStatusType::UpgradedGift(gift) => gift.model_custom_emoji_id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `TDLib` user as JSON: the Rust struct has no `Default`.
    fn tdlib_user() -> types::User {
        serde_json::from_value(serde_json::json!({
            "id": 7,
            "first_name": "Ada",
            "last_name": "Test",
            "usernames": {
                "active_usernames": ["ada", "ada2"],
                "disabled_usernames": ["old"],
                "editable_username": "ada",
                "collectible_usernames": []
            },
            "phone_number": "9996612345",
            "status": { "@type": "userStatusEmpty" },
            "accent_color_id": 3,
            "background_custom_emoji_id": "0",
            "profile_accent_color_id": -1,
            "profile_background_custom_emoji_id": "0",
            "emoji_status": {
                "type": { "@type": "emojiStatusTypeCustomEmoji", "custom_emoji_id": "42" },
                "expiration_date": 0
            },
            "is_contact": true,
            "is_mutual_contact": false,
            "is_close_friend": false,
            "verification_status": {
                "is_verified": true,
                "is_scam": false,
                "is_fake": true,
                "bot_verification_icon_custom_emoji_id": "0"
            },
            "is_premium": true,
            "is_support": false,
            "restricts_new_chats": false,
            "paid_message_star_count": 0,
            "have_access": true,
            "type": { "@type": "userTypeRegular" },
            "language_code": "en",
            "added_to_attachment_menu": false
        }))
        .unwrap()
    }

    #[test]
    fn user_data_keeps_the_user_fields() {
        let data = UserData::from(tdlib_user());
        assert_eq!(
            data,
            UserData {
                id: 7,
                first_name: "Ada".to_owned(),
                last_name: "Test".to_owned(),
                usernames: vec!["ada".to_owned(), "ada2".to_owned()],
                phone_number: Redacted("9996612345".to_owned()),
                status: UserStatus::Empty,
                was_online: 0,
                is_verified: true,
                is_premium: true,
                is_scam: false,
                is_fake: true,
                is_contact: true,
                is_mutual_contact: false,
                kind: UserKind::Regular,
                profile_photo: 0,
                accent_color_id: 3,
                emoji_status: 42,
            }
        );
    }

    #[test]
    fn user_data_accepts_missing_optional_fields() {
        let mut user = tdlib_user();
        user.usernames = None;
        user.emoji_status = None;
        user.verification_status = None;
        let data = UserData::from(user);
        assert_eq!(data.usernames, Vec::<String>::new());
        assert_eq!(data.emoji_status, 0);
        assert!(!data.is_verified && !data.is_scam && !data.is_fake);
    }

    #[test]
    fn every_status_converts() {
        use enums::UserStatus as Td;

        let hidden = false;
        let cases = [
            (Td::Empty, (UserStatus::Empty, 0)),
            (
                Td::Online(types::UserStatusOnline { expires: 5 }),
                (UserStatus::Online, 0),
            ),
            (
                Td::Offline(types::UserStatusOffline { was_online: 9 }),
                (UserStatus::Offline, 9),
            ),
            (
                Td::Recently(types::UserStatusRecently {
                    by_my_privacy_settings: hidden,
                }),
                (UserStatus::Recently, 0),
            ),
            (
                Td::LastWeek(types::UserStatusLastWeek {
                    by_my_privacy_settings: hidden,
                }),
                (UserStatus::LastWeek, 0),
            ),
            (
                Td::LastMonth(types::UserStatusLastMonth {
                    by_my_privacy_settings: hidden,
                }),
                (UserStatus::LastMonth, 0),
            ),
        ];
        for (status, expected) in cases {
            assert_eq!(UserStatus::from_tdlib(&status), expected, "{status:?}");
        }
    }

    #[test]
    fn every_user_type_converts() {
        let bot: enums::UserType = serde_json::from_value(serde_json::json!({
            "@type": "userTypeBot",
            "can_be_edited": false,
            "can_join_groups": true,
            "can_read_all_group_messages": false,
            "has_main_web_app": false,
            "has_topics": false,
            "allows_users_to_create_topics": false,
            "is_inline": false,
            "inline_query_placeholder": "",
            "need_location": false,
            "can_connect_to_business": false,
            "can_be_added_to_attachment_menu": false,
            "active_user_count": 0
        }))
        .unwrap();
        assert_eq!(UserKind::from(&bot), UserKind::Bot);
        assert_eq!(UserKind::from(&enums::UserType::Regular), UserKind::Regular);
        assert_eq!(UserKind::from(&enums::UserType::Deleted), UserKind::Deleted);
        assert_eq!(UserKind::from(&enums::UserType::Unknown), UserKind::Unknown);
    }

    #[test]
    fn full_name_trims_empty_parts() {
        let mut data = UserData {
            first_name: "Ada".to_owned(),
            ..UserData::default()
        };
        assert_eq!(data.full_name(), "Ada");
        data.first_name.clear();
        assert_eq!(data.full_name(), "");
    }
}
