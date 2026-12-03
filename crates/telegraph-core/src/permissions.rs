// SPDX-License-Identifier: GPL-3.0-or-later

//! What the account can do in a chat.

use tdlib_rs::types::ChatPermissions;

use crate::model::group::{
    BasicGroupData, MemberStatus, Membership, SecretChatData, SecretChatState, SupergroupData,
};
use crate::model::user::UserKind;

/// The other side of a chat, with the data that decides if the account can write.
#[derive(Clone, Copy, Debug)]
pub enum Peer<'a> {
    /// A private chat with a user.
    User(UserKind),
    /// A secret chat.
    Secret(&'a SecretChatData),
    /// A basic group.
    BasicGroup(&'a BasicGroupData),
    /// A supergroup or a channel.
    Supergroup(&'a SupergroupData),
}

/// Tells if the account can send a message to a chat.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CanSend {
    /// The account can write.
    Yes,
    /// The account cannot write.
    No(NoSendReason),
}

/// Why the account cannot send a message.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NoSendReason {
    /// The chat does not accept messages from the account.
    Forbidden,
    /// The account reads the channel and is not an administrator who can post.
    ChannelReader,
    /// The group or channel is public, and the account is not a member.
    NotJoined,
}

/// Returns if the account can send a message. `chat` has the default permissions of the
/// members.
#[must_use]
pub fn can_send(peer: Peer<'_>, chat: &ChatPermissions) -> CanSend {
    match peer {
        Peer::User(UserKind::Regular | UserKind::Bot) => CanSend::Yes,
        Peer::User(UserKind::Deleted | UserKind::Unknown) => FORBIDDEN,
        Peer::Secret(secret) => allow_if(secret.state == SecretChatState::Ready),
        Peer::BasicGroup(group) => group_member(group.status, group.membership, chat),
        Peer::Supergroup(group) => supergroup(group, chat),
    }
}

const FORBIDDEN: CanSend = CanSend::No(NoSendReason::Forbidden);

fn allow_if(is_allowed: bool) -> CanSend {
    if is_allowed { CanSend::Yes } else { FORBIDDEN }
}

fn supergroup(group: &SupergroupData, chat: &ChatPermissions) -> CanSend {
    if group.status == MemberStatus::Banned {
        return FORBIDDEN;
    }
    if !group.membership.is_member {
        return if group.usernames.is_empty() {
            FORBIDDEN
        } else {
            CanSend::No(NoSendReason::NotJoined)
        };
    }
    if !group.is_channel {
        return group_member(group.status, group.membership, chat);
    }
    let can_post = match group.status {
        MemberStatus::Creator => true,
        MemberStatus::Administrator => group.membership.status_allows_messages,
        _ => false,
    };
    if can_post {
        CanSend::Yes
    } else {
        CanSend::No(NoSendReason::ChannelReader)
    }
}

/// The rules of a basic group and of a supergroup that is not a channel.
fn group_member(status: MemberStatus, membership: Membership, chat: &ChatPermissions) -> CanSend {
    if !membership.is_member {
        return FORBIDDEN;
    }
    match status {
        MemberStatus::Creator | MemberStatus::Administrator => CanSend::Yes,
        MemberStatus::Member => allow_if(chat.can_send_basic_messages),
        MemberStatus::Restricted => {
            allow_if(chat.can_send_basic_messages && membership.status_allows_messages)
        }
        MemberStatus::Left | MemberStatus::Banned => FORBIDDEN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use MemberStatus::{Administrator, Banned, Creator, Left, Member, Restricted};

    const NOT_JOINED: CanSend = CanSend::No(NoSendReason::NotJoined);
    const READER: CanSend = CanSend::No(NoSendReason::ChannelReader);

    fn permissions(can_send_basic_messages: bool) -> ChatPermissions {
        ChatPermissions {
            can_send_basic_messages,
            ..ChatPermissions::default()
        }
    }

    fn membership(is_member: bool, status_allows_messages: bool) -> Membership {
        Membership {
            is_member,
            status_allows_messages,
        }
    }

    #[test]
    fn a_private_chat_needs_a_living_user() {
        let chat = permissions(true);
        for (kind, expected) in [
            (UserKind::Regular, CanSend::Yes),
            (UserKind::Bot, CanSend::Yes),
            (UserKind::Deleted, FORBIDDEN),
            (UserKind::Unknown, FORBIDDEN),
        ] {
            assert_eq!(can_send(Peer::User(kind), &chat), expected, "{kind:?}");
        }
    }

    #[test]
    fn a_secret_chat_needs_the_ready_state() {
        for (state, expected) in [
            (SecretChatState::Pending, FORBIDDEN),
            (SecretChatState::Ready, CanSend::Yes),
            (SecretChatState::Closed, FORBIDDEN),
        ] {
            let secret = SecretChatData {
                state,
                ..SecretChatData::default()
            };
            let result = can_send(Peer::Secret(&secret), &permissions(true));
            assert_eq!(result, expected, "{state:?}");
        }
    }

    #[test]
    fn a_group_follows_the_status_and_the_permissions() {
        // status, is member, status allows, chat allows, expected
        for (status, is_member, status_allows, chat_allows, expected) in [
            (Creator, true, true, false, CanSend::Yes),
            (Creator, false, true, true, FORBIDDEN),
            (Administrator, true, false, false, CanSend::Yes),
            (Member, true, true, true, CanSend::Yes),
            (Member, true, true, false, FORBIDDEN),
            (Restricted, true, true, true, CanSend::Yes),
            (Restricted, true, false, true, FORBIDDEN),
            (Restricted, true, true, false, FORBIDDEN),
            (Restricted, false, true, true, FORBIDDEN),
            (Left, false, true, true, FORBIDDEN),
            (Banned, false, true, true, FORBIDDEN),
        ] {
            let group = BasicGroupData {
                status,
                membership: membership(is_member, status_allows),
                ..BasicGroupData::default()
            };
            let supergroup = SupergroupData {
                status,
                membership: membership(is_member, status_allows),
                ..SupergroupData::default()
            };
            let chat = permissions(chat_allows);
            let case = format!("{status:?} {is_member} {status_allows} {chat_allows}");
            assert_eq!(
                can_send(Peer::BasicGroup(&group), &chat),
                expected,
                "{case}"
            );
            assert_eq!(
                can_send(Peer::Supergroup(&supergroup), &chat),
                expected,
                "{case}"
            );
        }
    }

    #[test]
    fn a_channel_lets_only_posting_administrators_write() {
        for (status, is_member, status_allows, expected) in [
            (Creator, true, true, CanSend::Yes),
            (Administrator, true, true, CanSend::Yes),
            (Administrator, true, false, READER),
            (Member, true, true, READER),
            (Restricted, true, true, READER),
            (Banned, false, true, FORBIDDEN),
        ] {
            let channel = SupergroupData {
                is_channel: true,
                status,
                membership: membership(is_member, status_allows),
                ..SupergroupData::default()
            };
            let result = can_send(Peer::Supergroup(&channel), &permissions(true));
            assert_eq!(result, expected, "{status:?} {status_allows}");
        }
    }

    #[test]
    fn only_a_public_group_or_channel_offers_to_join() {
        for is_channel in [false, true] {
            for status in [Left, Restricted, Creator] {
                let mut group = SupergroupData {
                    is_channel,
                    status,
                    membership: membership(false, true),
                    usernames: vec!["public".to_owned()],
                    ..SupergroupData::default()
                };
                let chat = permissions(true);
                assert_eq!(can_send(Peer::Supergroup(&group), &chat), NOT_JOINED);
                group.usernames.clear();
                assert_eq!(can_send(Peer::Supergroup(&group), &chat), FORBIDDEN);
            }
        }
    }
}
