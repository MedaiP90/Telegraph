// SPDX-License-Identifier: GPL-3.0-or-later

//! Where a forwarded or replied message comes from.

use tdlib_rs::{enums, types};

/// The first author of a message.
#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(missing_docs, reason = "the fields have the names of `TDLib`")]
pub enum Origin {
    User(i64),
    /// A user who hides the account. Only the name is known.
    HiddenUser(String),
    /// A group, or an anonymous administrator of it. The signature can be empty.
    Chat {
        chat_id: i64,
        signature: String,
    },
    /// A channel post. The signature can be empty.
    Channel {
        chat_id: i64,
        signature: String,
    },
    /// A message from another application. Only the name is known.
    Import(String),
}

impl From<&enums::MessageOrigin> for Origin {
    fn from(origin: &enums::MessageOrigin) -> Self {
        use enums::MessageOrigin as Source;

        match origin {
            Source::User(user) => Self::User(user.sender_user_id),
            Source::HiddenUser(user) => Self::HiddenUser(user.sender_name.clone()),
            Source::Chat(chat) => Self::Chat {
                chat_id: chat.sender_chat_id,
                signature: chat.author_signature.clone(),
            },
            Source::Channel(channel) => Self::Channel {
                chat_id: channel.chat_id,
                signature: channel.author_signature.clone(),
            },
        }
    }
}

/// Returns the origin to show above a message. `None` if the message is not a forward
/// and not an import.
#[must_use]
pub fn forward_origin(
    forward: Option<&types::MessageForwardInfo>,
    import: Option<&types::MessageImportInfo>,
) -> Option<Origin> {
    forward
        .map(|info| Origin::from(&info.origin))
        .or_else(|| import.map(|info| Origin::Import(info.sender_name.clone())))
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn origin(value: Value) -> Origin {
        Origin::from(&serde_json::from_value::<enums::MessageOrigin>(value).unwrap())
    }

    #[test]
    fn each_tdlib_origin_has_its_kind() {
        let cases = [
            (
                json!({ "@type": "messageOriginUser", "sender_user_id": 5 }),
                Origin::User(5),
            ),
            (
                json!({ "@type": "messageOriginHiddenUser", "sender_name": "Ada" }),
                Origin::HiddenUser("Ada".to_owned()),
            ),
            (
                json!({ "@type": "messageOriginChat", "sender_chat_id": 6,
                        "author_signature": "" }),
                Origin::Chat {
                    chat_id: 6,
                    signature: String::new(),
                },
            ),
            (
                json!({ "@type": "messageOriginChannel", "chat_id": 7, "message_id": 1,
                        "author_signature": "Ada" }),
                Origin::Channel {
                    chat_id: 7,
                    signature: "Ada".to_owned(),
                },
            ),
        ];
        for (value, expected) in cases {
            assert_eq!(origin(value), expected);
        }
    }

    #[test]
    fn an_import_has_the_name_of_its_sender() {
        let import = types::MessageImportInfo {
            sender_name: "Ada".to_owned(),
            date: 1,
        };
        assert_eq!(
            forward_origin(None, Some(&import)),
            Some(Origin::Import("Ada".to_owned()))
        );
        assert_eq!(forward_origin(None, None), None);
    }
}
