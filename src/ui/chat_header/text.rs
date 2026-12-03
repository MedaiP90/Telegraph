// SPDX-License-Identifier: GPL-3.0-or-later

//! The translated status line of the chat header.

use gettextrs::{gettext, ngettext};
use gtk::glib;
use gtk::prelude::*;
use telegraph_core::PeerStatus;

use crate::session::{BasicGroup, Chat, Session, Supergroup};
use crate::ui::chat_row::{message_time, peer_user};

/// Returns the status line of a chat. Empty if there is nothing to say.
pub(super) fn subtitle(chat: &Chat, session: &Session) -> String {
    let action = chat.action_text();
    if !action.is_empty() {
        return action;
    }
    if let Some(user) = peer_user(chat, session) {
        return status_text(user.peer_status());
    }
    let related = chat.related_object();
    if let Some(group) = related.downcast_ref::<BasicGroup>() {
        members_text(group.member_count(), chat.online_member_count())
    } else if let Some(group) = related.downcast_ref::<Supergroup>() {
        if group.is_channel() {
            subscribers_text(group.member_count())
        } else {
            members_text(group.member_count(), chat.online_member_count())
        }
    } else {
        String::new()
    }
}

fn status_text(status: PeerStatus) -> String {
    match status {
        PeerStatus::ServiceNotifications => gettext("service notifications"),
        PeerStatus::Bot => gettext("bot"),
        PeerStatus::Online => gettext("online"),
        PeerStatus::LastSeen(unix) => last_seen_text(unix),
        PeerStatus::Recently => gettext("last seen recently"),
        PeerStatus::LastWeek => gettext("last seen within a week"),
        PeerStatus::LastMonth => gettext("last seen within a month"),
        PeerStatus::LongTimeAgo => gettext("last seen a long time ago"),
    }
}

fn last_seen_text(unix: i64) -> String {
    let Ok(now) = glib::DateTime::now_local() else {
        return String::new();
    };
    // Translators: {time} is a clock time, a day of the week, or a date.
    gettext("last seen {time}").replace("{time}", &message_time(unix, &now))
}

/// A count of 0 is unknown: `TDLib` did not send it yet.
fn members_text(members: i32, online: i32) -> String {
    let Some(members) = known_count(members) else {
        return String::new();
    };
    let members_part = counted(&ngettext("{n} member", "{n} members", members), members);
    let Some(online) = known_count(online) else {
        return members_part;
    };
    let online_part = counted(&ngettext("{n} online", "{n} online", online), online);
    // Translators: for example "5 members, 2 online".
    gettext("{members}, {online}")
        .replace("{members}", &members_part)
        .replace("{online}", &online_part)
}

fn subscribers_text(subscribers: i32) -> String {
    known_count(subscribers).map_or_else(String::new, |count| {
        counted(&ngettext("{n} subscriber", "{n} subscribers", count), count)
    })
}

fn known_count(count: i32) -> Option<u32> {
    u32::try_from(count).ok().filter(|&count| count > 0)
}

fn counted(template: &str, count: u32) -> String {
    template.replace("{n}", &count.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn members_text_has_only_the_known_counts() {
        assert_eq!(members_text(0, 3), "");
        assert_eq!(members_text(1, 0), "1 member");
        assert_eq!(members_text(5, 2), "5 members, 2 online");
        assert_eq!(subscribers_text(0), "");
        assert_eq!(subscribers_text(2), "2 subscribers");
    }
}
