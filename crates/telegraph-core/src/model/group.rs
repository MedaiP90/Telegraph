// SPDX-License-Identifier: GPL-3.0-or-later

//! The data of basic groups, supergroups (and channels), and secret chats.

use tdlib_rs::{enums, types};

use super::user::active_usernames;

/// Status of the current user in a group or channel.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MemberStatus {
    /// Owner.
    Creator,
    /// Administrator.
    Administrator,
    /// Member without special rights.
    Member,
    /// Has limits on what they can do.
    Restricted,
    /// Not a member.
    #[default]
    Left,
    /// Banned from the chat.
    Banned,
}

/// State of a secret chat.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SecretChatState {
    /// Waits for the other user to come online.
    #[default]
    Pending,
    /// Ready for messages.
    Ready,
    /// Closed: no more messages.
    Closed,
}

/// What the status of the current user permits.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Membership {
    /// The user is in the group or channel.
    pub is_member: bool,
    /// The status gives the right to write. It is `false` for an administrator who
    /// cannot post in a channel, and for a restricted user who cannot send messages.
    pub status_allows_messages: bool,
}

/// The data of one basic group.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BasicGroupData {
    /// Basic group identifier.
    pub id: i64,
    /// Number of members.
    pub member_count: i32,
    /// Status of the current user.
    pub status: MemberStatus,
    /// What the status permits.
    pub membership: Membership,
}

/// The data of one supergroup or channel.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent flags of the TDLib supergroup"
)]
pub struct SupergroupData {
    /// Supergroup identifier.
    pub id: i64,
    /// Active usernames. The first one is the primary username.
    pub usernames: Vec<String>,
    /// It is a channel.
    pub is_channel: bool,
    /// Telegram verified it.
    pub is_verified: bool,
    /// Many users reported it as a scam.
    pub is_scam: bool,
    /// Many users reported it as a fake.
    pub is_fake: bool,
    /// Number of members. 0 if unknown.
    pub member_count: i32,
    /// Status of the current user.
    pub status: MemberStatus,
    /// What the status permits.
    pub membership: Membership,
    /// The messages are in topics.
    pub is_forum: bool,
}

/// The data of one secret chat.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SecretChatData {
    /// Secret chat identifier.
    pub id: i32,
    /// The other user.
    pub user_id: i64,
    /// State of the chat.
    pub state: SecretChatState,
    /// The current user created the chat.
    pub is_outbound: bool,
}

impl From<&enums::ChatMemberStatus> for MemberStatus {
    fn from(status: &enums::ChatMemberStatus) -> Self {
        use enums::ChatMemberStatus as Td;

        match status {
            Td::Creator(_) => Self::Creator,
            Td::Administrator(_) => Self::Administrator,
            Td::Member(_) => Self::Member,
            Td::Restricted(_) => Self::Restricted,
            Td::Left => Self::Left,
            Td::Banned(_) => Self::Banned,
        }
    }
}

impl From<&enums::ChatMemberStatus> for Membership {
    fn from(status: &enums::ChatMemberStatus) -> Self {
        use enums::ChatMemberStatus as Td;

        let (is_member, status_allows_messages) = match status {
            Td::Creator(creator) => (creator.is_member, true),
            Td::Administrator(admin) => (true, admin.rights.can_post_messages),
            Td::Member(_) => (true, true),
            Td::Restricted(restricted) => (
                restricted.is_member,
                restricted.permissions.can_send_basic_messages,
            ),
            Td::Left | Td::Banned(_) => (false, false),
        };
        Self {
            is_member,
            status_allows_messages,
        }
    }
}

impl From<&enums::SecretChatState> for SecretChatState {
    fn from(state: &enums::SecretChatState) -> Self {
        match state {
            enums::SecretChatState::Pending => Self::Pending,
            enums::SecretChatState::Ready => Self::Ready,
            enums::SecretChatState::Closed => Self::Closed,
        }
    }
}

impl From<types::BasicGroup> for BasicGroupData {
    fn from(group: types::BasicGroup) -> Self {
        Self {
            id: group.id,
            member_count: group.member_count,
            status: MemberStatus::from(&group.status),
            membership: Membership::from(&group.status),
        }
    }
}

impl From<types::Supergroup> for SupergroupData {
    fn from(group: types::Supergroup) -> Self {
        let verification = group.verification_status.unwrap_or_default();
        Self {
            id: group.id,
            usernames: active_usernames(group.usernames),
            is_channel: group.is_channel,
            is_verified: verification.is_verified,
            is_scam: verification.is_scam,
            is_fake: verification.is_fake,
            member_count: group.member_count,
            status: MemberStatus::from(&group.status),
            membership: Membership::from(&group.status),
            is_forum: group.is_forum,
        }
    }
}

impl From<types::SecretChat> for SecretChatData {
    fn from(chat: types::SecretChat) -> Self {
        Self {
            id: chat.id,
            user_id: chat.user_id,
            state: SecretChatState::from(&chat.state),
            is_outbound: chat.is_outbound,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_group_converts() {
        let group = types::BasicGroup {
            id: 3,
            member_count: 5,
            status: enums::ChatMemberStatus::Left,
            is_active: true,
            upgraded_to_supergroup_id: 0,
        };
        assert_eq!(
            BasicGroupData::from(group),
            BasicGroupData {
                id: 3,
                member_count: 5,
                status: MemberStatus::Left,
                membership: Membership::default(),
            }
        );
    }

    #[test]
    fn membership_reads_the_flags_of_the_status() {
        let restricted = enums::ChatMemberStatus::Restricted(types::ChatMemberStatusRestricted {
            is_member: true,
            restricted_until_date: 0,
            permissions: types::ChatPermissions::default(),
        });
        assert_eq!(
            Membership::from(&restricted),
            Membership {
                is_member: true,
                status_allows_messages: false,
            }
        );
        assert_eq!(
            Membership::from(&enums::ChatMemberStatus::Left),
            Membership::default()
        );
    }

    #[test]
    fn secret_chat_converts() {
        let chat = types::SecretChat {
            id: 4,
            user_id: 7,
            state: enums::SecretChatState::Ready,
            is_outbound: true,
            key_hash: String::new(),
            layer: 0,
        };
        assert_eq!(
            SecretChatData::from(chat),
            SecretChatData {
                id: 4,
                user_id: 7,
                state: SecretChatState::Ready,
                is_outbound: true,
            }
        );
    }

    #[test]
    fn member_status_converts() {
        let member = enums::ChatMemberStatus::Member(types::ChatMemberStatusMember {
            member_until_date: 0,
        });
        assert_eq!(MemberStatus::from(&member), MemberStatus::Member);
        assert_eq!(
            MemberStatus::from(&enums::ChatMemberStatus::Left),
            MemberStatus::Left
        );
    }
}
