// SPDX-License-Identifier: GPL-3.0-or-later

//! The deletion of messages: what the account can do, and the requests.

use tdlib_rs::{enums, functions, types};

use crate::client::Client;
use crate::error::Result;
use crate::model::chat::{ChatKind, MessageSender};

/// Who the deletion of messages can reach.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeleteReach {
    /// The user decides if the deletion is also for the other people.
    UserChoice,
    /// The messages go away for all people.
    Everyone,
    /// The other people keep the messages.
    OnlySelf,
}

impl DeleteReach {
    /// Returns the reach that applies to all the messages. `None` if one request cannot
    /// delete all of them.
    #[must_use]
    pub fn of(properties: &[types::MessageProperties]) -> Option<Self> {
        if properties.is_empty() {
            return None;
        }
        let only_self = properties.iter().all(|p| p.can_be_deleted_only_for_self);
        let all_users = properties.iter().all(|p| p.can_be_deleted_for_all_users);
        match (only_self, all_users) {
            (true, true) => Some(Self::UserChoice),
            (false, true) => Some(Self::Everyone),
            (true, false) => Some(Self::OnlySelf),
            (false, false) => None,
        }
    }
}

/// The one other user of a supergroup who sent all the messages of a deletion.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ModerationTarget {
    /// Supergroup of the messages.
    pub supergroup_id: i64,
    /// Sender of the messages.
    pub user_id: i64,
}

impl ModerationTarget {
    /// Returns the target of the messages with these senders. `None` outside a
    /// supergroup, or if the senders are not one user other than `my_id`.
    #[must_use]
    pub fn of(kind: ChatKind, senders: &[MessageSender], my_id: i64) -> Option<Self> {
        let ChatKind::Supergroup {
            supergroup_id,
            is_channel: false,
        } = kind
        else {
            return None;
        };
        let (&first, rest) = senders.split_first()?;
        let MessageSender::User(user_id) = first else {
            return None;
        };
        let is_one_other = user_id != my_id && rest.iter().all(|&sender| sender == first);
        is_one_other.then_some(Self {
            supergroup_id,
            user_id,
        })
    }
}

/// Actions of an administrator against the sender of the deleted messages. It tells
/// which actions are possible, or which actions the user selected.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Moderation {
    /// Report the messages as spam.
    pub report_spam: bool,
    /// Ban the sender from the supergroup.
    pub ban: bool,
    /// Delete all the messages of the sender.
    pub delete_all: bool,
}

impl Moderation {
    /// Returns what the account with `status` can do about the messages.
    fn available(
        properties: &[types::MessageProperties],
        status: &enums::ChatMemberStatus,
    ) -> Self {
        let (can_ban, can_delete) = match status {
            enums::ChatMemberStatus::Creator(_) => (true, true),
            enums::ChatMemberStatus::Administrator(admin) => (
                admin.rights.can_restrict_members,
                admin.rights.can_delete_messages,
            ),
            _ => (false, false),
        };
        Self {
            report_spam: properties.iter().all(|p| p.can_report_supergroup_spam),
            ban: can_ban,
            delete_all: can_delete,
        }
    }
}

/// What the account can do with a set of messages.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeleteOptions {
    /// Who the deletion can reach.
    pub reach: DeleteReach,
    /// Actions against the sender. All are `false` without a target.
    pub moderation: Moderation,
}

/// A deletion that the user confirmed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Deletion {
    /// Chat of the messages.
    pub chat_id: i64,
    /// The messages to delete.
    pub message_ids: Vec<i64>,
    /// Delete the messages for all people.
    pub revoke: bool,
    /// Sender that `moderation` applies to.
    pub target: Option<ModerationTarget>,
    /// The selected actions against the target.
    pub moderation: Moderation,
}

impl Client {
    /// Returns what the account can do with the messages. `None` if one request cannot
    /// delete all of them.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects a request.
    pub async fn delete_options(
        &self,
        chat_id: i64,
        message_ids: &[i64],
        target: Option<ModerationTarget>,
    ) -> Result<Option<DeleteOptions>> {
        // ponytail: one request after the other. `TDLib` answers from its cache.
        let mut properties = Vec::with_capacity(message_ids.len());
        for &message_id in message_ids {
            properties.push(self.message_properties(chat_id, message_id).await?);
        }
        let Some(reach) = DeleteReach::of(&properties) else {
            return Ok(None);
        };
        let moderation = match target {
            Some(target) => {
                let enums::Supergroup::Supergroup(group) =
                    functions::get_supergroup(target.supergroup_id, self.id()).await?;
                Moderation::available(&properties, &group.status)
            }
            None => Moderation::default(),
        };
        Ok(Some(DeleteOptions { reach, moderation }))
    }

    /// Deletes the messages and does the selected actions against their sender.
    ///
    /// `TDLib` reports the removal with `updateDeleteMessages`.
    ///
    /// # Errors
    ///
    /// Returns the error of the first request that `TDLib` rejects. The requests after
    /// it do not run.
    pub async fn delete_messages(&self, deletion: Deletion) -> Result<()> {
        let Deletion {
            chat_id,
            message_ids,
            revoke,
            target,
            moderation,
        } = deletion;
        let sender = target.map(|target| {
            enums::MessageSender::User(types::MessageSenderUser {
                user_id: target.user_id,
            })
        });
        // The report needs the messages, so it goes first.
        if let Some(target) = target.filter(|_| moderation.report_spam) {
            functions::report_supergroup_spam(target.supergroup_id, message_ids.clone(), self.id())
                .await?;
        }
        match sender.clone().filter(|_| moderation.delete_all) {
            // This also deletes the selected messages.
            Some(sender) => {
                functions::delete_chat_messages_by_sender(chat_id, sender, self.id()).await?;
            }
            None => functions::delete_messages(chat_id, message_ids, revoke, self.id()).await?,
        }
        // The ban goes last: if it fails, the messages are already gone.
        if let Some(sender) = sender.filter(|_| moderation.ban) {
            let banned = enums::ChatMemberStatus::Banned(types::ChatMemberStatusBanned {
                banned_until_date: 0,
            });
            functions::set_chat_member_status(chat_id, sender, banned, self.id()).await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: i64 = 1;
    const SUPERGROUP: ChatKind = ChatKind::Supergroup {
        supergroup_id: 5,
        is_channel: false,
    };

    fn properties(only_self: bool, all_users: bool) -> types::MessageProperties {
        types::MessageProperties {
            can_be_deleted_only_for_self: only_self,
            can_be_deleted_for_all_users: all_users,
            ..types::MessageProperties::default()
        }
    }

    #[test]
    fn the_properties_give_the_reach() {
        let reach = |only_self, all_users| DeleteReach::of(&[properties(only_self, all_users)]);
        assert_eq!(reach(true, true), Some(DeleteReach::UserChoice));
        assert_eq!(reach(false, true), Some(DeleteReach::Everyone));
        assert_eq!(reach(true, false), Some(DeleteReach::OnlySelf));
        assert_eq!(reach(false, false), None);
    }

    #[test]
    fn all_messages_must_allow_an_option() {
        let both = properties(true, true);
        let only_self = properties(true, false);
        let everyone = properties(false, true);
        let reach = |list: &[&types::MessageProperties]| {
            DeleteReach::of(&list.iter().map(|&p| p.clone()).collect::<Vec<_>>())
        };
        assert_eq!(reach(&[&both, &both]), Some(DeleteReach::UserChoice));
        assert_eq!(reach(&[&both, &only_self]), Some(DeleteReach::OnlySelf));
        assert_eq!(reach(&[&both, &everyone]), Some(DeleteReach::Everyone));
        assert_eq!(reach(&[&only_self, &everyone]), None);
        assert_eq!(reach(&[&both, &properties(false, false)]), None);
        assert_eq!(reach(&[]), None);
    }

    #[test]
    fn only_one_other_user_of_a_supergroup_is_a_target() {
        let other = MessageSender::User(2);
        let target = |kind, senders: &[MessageSender]| ModerationTarget::of(kind, senders, ME);
        assert_eq!(
            target(SUPERGROUP, &[other, other]),
            Some(ModerationTarget {
                supergroup_id: 5,
                user_id: 2
            })
        );
        assert_eq!(target(SUPERGROUP, &[other, MessageSender::User(3)]), None);
        assert_eq!(target(SUPERGROUP, &[MessageSender::User(ME)]), None);
        assert_eq!(target(SUPERGROUP, &[MessageSender::Chat(2)]), None);
        assert_eq!(target(SUPERGROUP, &[]), None);
        assert_eq!(target(ChatKind::Private { user_id: 2 }, &[other]), None);
        let channel = ChatKind::Supergroup {
            supergroup_id: 5,
            is_channel: true,
        };
        assert_eq!(target(channel, &[other]), None);
    }

    #[test]
    fn the_rights_give_the_moderation() {
        let reportable = types::MessageProperties {
            can_report_supergroup_spam: true,
            ..types::MessageProperties::default()
        };
        let admin = enums::ChatMemberStatus::Administrator(types::ChatMemberStatusAdministrator {
            rights: types::ChatAdministratorRights {
                can_delete_messages: true,
                ..types::ChatAdministratorRights::default()
            },
            ..types::ChatMemberStatusAdministrator::default()
        });
        assert_eq!(
            Moderation::available(std::slice::from_ref(&reportable), &admin),
            Moderation {
                report_spam: true,
                ban: false,
                delete_all: true
            }
        );
        let mixed = [reportable, types::MessageProperties::default()];
        assert_eq!(
            Moderation::available(&mixed, &enums::ChatMemberStatus::Left),
            Moderation::default()
        );
    }
}
