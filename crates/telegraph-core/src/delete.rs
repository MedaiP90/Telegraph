// SPDX-License-Identifier: GPL-3.0-or-later

//! The deletion of messages: who a deletion can reach, and the request.

use tdlib_rs::{functions, types};

use crate::client::Client;
use crate::error::{Error, Result};

/// Who the deletion of a message can reach.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeleteReach {
    /// The user decides if the deletion is also for the other people.
    UserChoice,
    /// The message goes away for all people.
    Everyone,
    /// The other people keep the message.
    OnlySelf,
}

impl DeleteReach {
    /// Returns the reach for a message. `None` if the account cannot delete it.
    #[must_use]
    pub fn of(properties: &types::MessageProperties) -> Option<Self> {
        match (
            properties.can_be_deleted_only_for_self,
            properties.can_be_deleted_for_all_users,
        ) {
            (true, true) => Some(Self::UserChoice),
            (false, true) => Some(Self::Everyone),
            (true, false) => Some(Self::OnlySelf),
            (false, false) => None,
        }
    }
}

impl Client {
    /// Deletes the messages. With `revoke`, it deletes them for all people.
    ///
    /// `TDLib` reports the removal with `updateDeleteMessages`.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn delete_messages(
        &self,
        chat_id: i64,
        message_ids: Vec<i64>,
        revoke: bool,
    ) -> Result<()> {
        functions::delete_messages(chat_id, message_ids, revoke, self.id())
            .await
            .map_err(Error::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reach(only_self: bool, all_users: bool) -> Option<DeleteReach> {
        DeleteReach::of(&types::MessageProperties {
            can_be_deleted_only_for_self: only_self,
            can_be_deleted_for_all_users: all_users,
            ..types::MessageProperties::default()
        })
    }

    #[test]
    fn the_properties_give_the_reach() {
        assert_eq!(reach(true, true), Some(DeleteReach::UserChoice));
        assert_eq!(reach(false, true), Some(DeleteReach::Everyone));
        assert_eq!(reach(true, false), Some(DeleteReach::OnlySelf));
        assert_eq!(reach(false, false), None);
    }
}
