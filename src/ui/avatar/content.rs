// SPDX-License-Identifier: GPL-3.0-or-later

//! What the avatar of a user or chat shows.

use gtk::glib;
use gtk::prelude::*;

use crate::session::{Chat, ChatType, User, UserType};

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
}

/// The chats that show a symbol. The IDs are 0 until `TDLib` sends them.
#[derive(Clone, Copy, Debug)]
pub(super) struct SpecialChats {
    pub(super) saved_messages: i64,
    pub(super) replies: i64,
}

/// A model object that an avatar can show. A new type also needs a line in `as_avatar_item`.
trait AvatarItem {
    fn content(&self, special: SpecialChats) -> AvatarContent;

    /// Names of the properties that change the content.
    fn watched_properties(&self) -> &'static [&'static str];
}

impl AvatarItem for User {
    fn content(&self, _special: SpecialChats) -> AvatarContent {
        let content = AvatarContent {
            name: self.display_name(),
            photo: self.profile_photo(),
            icon: None,
        };
        if is_deleted(self) {
            content.with_icon(DELETED_ACCOUNT_ICON)
        } else {
            content
        }
    }

    fn watched_properties(&self) -> &'static [&'static str] {
        &["first-name", "last-name", "profile-photo", "user-type"]
    }
}

impl AvatarItem for Chat {
    fn content(&self, special: SpecialChats) -> AvatarContent {
        let content = AvatarContent {
            name: self.title(),
            photo: self.photo(),
            icon: None,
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

    fn watched_properties(&self) -> &'static [&'static str] {
        &["title", "photo"]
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

/// Returns the names of the properties of the item that change its avatar.
pub(super) fn watched_properties(item: &glib::Object) -> &'static [&'static str] {
    as_avatar_item(item).map_or(&[], AvatarItem::watched_properties)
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

fn is_deleted(user: &User) -> bool {
    user.user_type() == UserType::Deleted
}

#[cfg(test)]
mod tests {
    use telegraph_core::{ChatData, ChatKind, UserData, UserKind};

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
            }
        );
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
