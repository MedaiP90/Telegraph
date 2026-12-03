// SPDX-License-Identifier: GPL-3.0-or-later

//! Chooses what the chat header says about a user.

use crate::model::user::{UserKind, UserStatus};

/// User ID of the Telegram account that sends service notifications.
pub const SERVICE_NOTIFICATIONS_USER_ID: i64 = 777_000;

/// The kind of status to show for a user.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PeerStatus {
    /// The account of the service notifications.
    ServiceNotifications,
    /// A bot. Bots have no online status.
    Bot,
    /// Online now.
    Online,
    /// Offline since this Unix time.
    LastSeen(i64),
    /// The time is hidden: online recently.
    Recently,
    /// The time is hidden: online in the last week.
    LastWeek,
    /// The time is hidden: online in the last month.
    LastMonth,
    /// No online status is known.
    LongTimeAgo,
}

/// Returns the status to show. `was_online` is used only for an offline user.
#[must_use]
pub fn peer_status(
    user_id: i64,
    kind: UserKind,
    status: UserStatus,
    was_online: i64,
) -> PeerStatus {
    if user_id == SERVICE_NOTIFICATIONS_USER_ID {
        return PeerStatus::ServiceNotifications;
    }
    if kind == UserKind::Bot {
        return PeerStatus::Bot;
    }
    match status {
        UserStatus::Online => PeerStatus::Online,
        UserStatus::Offline if was_online > 0 => PeerStatus::LastSeen(was_online),
        UserStatus::Offline | UserStatus::Empty => PeerStatus::LongTimeAgo,
        UserStatus::Recently => PeerStatus::Recently,
        UserStatus::LastWeek => PeerStatus::LastWeek,
        UserStatus::LastMonth => PeerStatus::LastMonth,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn regular(status: UserStatus, was_online: i64) -> PeerStatus {
        peer_status(7, UserKind::Regular, status, was_online)
    }

    #[test]
    fn each_status_has_its_kind() {
        assert_eq!(regular(UserStatus::Online, 0), PeerStatus::Online);
        assert_eq!(regular(UserStatus::Recently, 0), PeerStatus::Recently);
        assert_eq!(regular(UserStatus::LastWeek, 0), PeerStatus::LastWeek);
        assert_eq!(regular(UserStatus::LastMonth, 0), PeerStatus::LastMonth);
        assert_eq!(regular(UserStatus::Empty, 0), PeerStatus::LongTimeAgo);
    }

    #[test]
    fn offline_needs_a_time() {
        assert_eq!(regular(UserStatus::Offline, 1), PeerStatus::LastSeen(1));
        assert_eq!(regular(UserStatus::Offline, 0), PeerStatus::LongTimeAgo);
    }

    #[test]
    fn bots_and_the_service_account_have_no_online_status() {
        assert_eq!(
            peer_status(7, UserKind::Bot, UserStatus::Online, 0),
            PeerStatus::Bot
        );
        assert_eq!(
            peer_status(
                SERVICE_NOTIFICATIONS_USER_ID,
                UserKind::Regular,
                UserStatus::Online,
                0
            ),
            PeerStatus::ServiceNotifications
        );
    }
}
