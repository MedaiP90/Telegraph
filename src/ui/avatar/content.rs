// SPDX-License-Identifier: GPL-3.0-or-later

//! What the avatar of a user or chat shows.

use gtk::glib;
use gtk::prelude::*;

use crate::session::{Chat, ChatType, User, UserStatus, UserType};

const SAVED_MESSAGES_ICON: &str = "user-bookmarks-symbolic";
const REPLIES_ICON: &str = "mail-reply-sender-symbolic";
const DELETED_ACCOUNT_ICON: &str = "ghost-symbolic";

/// Name, picture, and symbol of an avatar.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct AvatarContent {
    /// Gives the initials, the color, and the accessible label.
    pub(super) name: String,
    /// File ID of the photo. 0 for none.
    pub(super) photo: i32,
    /// Replaces the initials and the photo.
    pub(super) icon: Option<&'static str>,
    /// Shows the online dot.
    pub(super) online: bool,
}

/// An object that changes the avatar, and its properties to watch.
pub(super) type Source = (glib::Object, &'static [&'static str]);

/// The chats that show a symbol. The IDs are 0 until `TDLib` sends them.
#[derive(Clone, Copy, Debug)]
pub(super) struct SpecialChats {
    pub(super) saved_messages: i64,
    pub(super) replies: i64,
}

/// A model object that an avatar can show. A new type also needs a line in `as_avatar_item`.
trait AvatarItem {
    fn content(&self, special: SpecialChats) -> AvatarContent;

    /// The objects and properties that change the content.
    fn sources(&self) -> Vec<Source>;
}

impl AvatarItem for User {
    fn content(&self, _special: SpecialChats) -> AvatarContent {
        let content = AvatarContent {
            name: self.display_name(),
            photo: self.profile_photo(),
            icon: None,
            online: false,
        };
        if is_deleted(self) {
            content.with_icon(DELETED_ACCOUNT_ICON)
        } else {
            content
        }
    }

    fn sources(&self) -> Vec<Source> {
        let names = &["first-name", "last-name", "profile-photo", "user-type"];
        vec![(self.clone().upcast(), names)]
    }
}

impl AvatarItem for Chat {
    fn content(&self, special: SpecialChats) -> AvatarContent {
        let content = AvatarContent {
            name: self.title(),
            photo: self.photo(),
            icon: None,
            online: is_online_peer(self, special),
        };
        if self.chat_type() == ChatType::Private && self.id() == special.saved_messages {
            content.with_icon(SAVED_MESSAGES_ICON)
        } else if self.id() == special.replies {
            content.with_icon(REPLIES_ICON)
        } else if self
            .related_object()
            .downcast_ref::<User>()
            .is_some_and(is_deleted)
        {
            content.with_icon(DELETED_ACCOUNT_ICON)
        } else {
            content
        }
    }

    fn sources(&self) -> Vec<Source> {
        let mut sources: Vec<Source> = vec![(self.clone().upcast(), &["title", "photo"])];
        let related = self.related_object();
        if related.is::<User>() {
            sources.push((related, &["status", "user-type"]));
        }
        sources
    }
}

/// The only place that knows the types: the `item` property holds any object.
fn as_avatar_item(item: &glib::Object) -> Option<&dyn AvatarItem> {
    if let Some(user) = item.downcast_ref::<User>() {
        Some(user)
    } else if let Some(chat) = item.downcast_ref::<Chat>() {
        Some(chat)
    } else {
        None
    }
}

/// Returns the objects and properties that change the avatar of the item.
pub(super) fn sources(item: &glib::Object) -> Vec<Source> {
    as_avatar_item(item).map_or_else(Vec::new, AvatarItem::sources)
}

impl AvatarContent {
    /// Returns the content for a `User` or a `Chat`. Other objects give an empty avatar.
    pub(super) fn of(item: &glib::Object, special: SpecialChats) -> Self {
        as_avatar_item(item).map_or_else(Self::default, |item| item.content(special))
    }

    fn with_icon(self, icon: &'static str) -> Self {
        Self {
            photo: 0,
            icon: Some(icon),
            ..self
        }
    }
}

/// Tells if the chat is a private chat with a person who is online.
/// Bots and Saved Messages never show as online.
fn is_online_peer(chat: &Chat, special: SpecialChats) -> bool {
    chat.chat_type() == ChatType::Private
        && chat.id() != special.saved_messages
        && chat
            .related_object()
            .downcast_ref::<User>()
            .is_some_and(|user| {
                user.user_type() == UserType::Regular && user.status() == UserStatus::Online
            })
}

fn is_deleted(user: &User) -> bool {
    user.user_type() == UserType::Deleted
}

#[cfg(test)]
mod tests {
    use telegraph_core::{ChatData, ChatKind, UserData, UserKind, UserStatus as StatusData};

    use super::*;

    const SPECIAL: SpecialChats = SpecialChats {
        saved_messages: 1,
        replies: 2,
    };
    const PHOTO: i32 = 9;

    fn user(kind: UserKind) -> User {
        User::new(UserData {
            id: 3,
            first_name: "Ada".to_owned(),
            profile_photo: PHOTO,
            kind,
            ..UserData::default()
        })
    }

    fn private_chat(id: i64, kind: UserKind) -> glib::Object {
        let data = ChatData {
            id,
            kind: ChatKind::Private { user_id: id },
            title: "Ada".to_owned(),
            photo: PHOTO,
            ..ChatData::default()
        };
        Chat::new(data, user(kind).upcast()).upcast()
    }

    fn icon_and_photo(item: &glib::Object) -> (Option<&'static str>, i32) {
        let content = AvatarContent::of(item, SPECIAL);
        (content.icon, content.photo)
    }

    #[test]
    fn a_regular_chat_shows_its_photo() {
        assert_eq!(
            AvatarContent::of(&private_chat(3, UserKind::Regular), SPECIAL),
            AvatarContent {
                name: "Ada".to_owned(),
                photo: PHOTO,
                icon: None,
                online: false,
            }
        );
    }

    #[test]
    fn only_a_private_chat_with_an_online_person_shows_the_dot() {
        let cases = [
            (3, UserKind::Regular, StatusData::Online, true),
            (3, UserKind::Regular, StatusData::Offline, false),
            (3, UserKind::Bot, StatusData::Online, false),
            (
                SPECIAL.saved_messages,
                UserKind::Regular,
                StatusData::Online,
                false,
            ),
        ];
        for (id, kind, status, online) in cases {
            let chat = private_chat(id, kind);
            let user = chat.downcast_ref::<Chat>().map(Chat::related_object);
            user.and_downcast::<User>()
                .expect("a private chat has a user")
                .apply_status(status, 0);
            assert_eq!(
                AvatarContent::of(&chat, SPECIAL).online,
                online,
                "chat {id}, {kind:?}, {status:?}"
            );
        }
    }

    #[test]
    fn special_chats_show_a_symbol_and_no_photo() {
        let cases = [
            (1, UserKind::Regular, SAVED_MESSAGES_ICON),
            (2, UserKind::Regular, REPLIES_ICON),
            (3, UserKind::Deleted, DELETED_ACCOUNT_ICON),
        ];
        for (id, kind, icon) in cases {
            assert_eq!(
                icon_and_photo(&private_chat(id, kind)),
                (Some(icon), 0),
                "chat {id}"
            );
        }
    }

    #[test]
    fn a_deleted_user_shows_the_ghost() {
        let deleted = user(UserKind::Deleted).upcast();
        assert_eq!(icon_and_photo(&deleted), (Some(DELETED_ACCOUNT_ICON), 0));
        let regular = user(UserKind::Regular).upcast();
        assert_eq!(icon_and_photo(&regular), (None, PHOTO));
    }
}
