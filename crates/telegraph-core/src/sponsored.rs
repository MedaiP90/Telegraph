// SPDX-License-Identifier: GPL-3.0-or-later

//! Official Telegram sponsored messages: their data, their requests, and their place.
//!
//! The Telegram API Terms of Service require that the application shows them (D-027).

use tdlib_rs::{enums, functions, types};

use crate::client::Client;
use crate::error::{Error, Result};
use crate::summary::{Summary, message_summary};

/// Hosts of Telegram. A link to one of them or to a subdomain opens without a question.
const TRUSTED_HOSTS: [&str; 8] = [
    "telegram.org",
    "telegram.me",
    "telegram.dog",
    "t.me",
    "telegra.ph",
    "te.legra.ph",
    "graph.org",
    "fragment.com",
];
const TRUSTED_SHORT_HOST: &str = "telesco.pe";
/// Hosts whose first path part is a public username.
const USERNAME_HOSTS: [&str; 3] = ["t.me", "telegram.me", "telegram.dog"];

/// One sponsored message of a chat.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SponsoredData {
    /// Identifier, unique in the chat among all messages.
    pub message_id: i64,
    /// The label is "Recommended" and not "Ad".
    pub is_recommended: bool,
    /// The user can report it.
    pub can_be_reported: bool,
    /// The text, or the caption of the media.
    pub text: types::FormattedText,
    /// What the content has in addition to the text. `None` for a text message.
    pub media: Option<Summary>,
    /// Title of the sponsored message.
    pub title: String,
    /// Label of the action button.
    pub button_text: String,
    /// Address that the button opens.
    pub url: String,
    /// File identifier of the photo of the sponsor. 0 for none.
    pub photo_file_id: i32,
    /// Information about the sponsor. Can be empty.
    pub sponsor_info: String,
    /// Information about the message. Can be empty.
    pub additional_info: String,
    /// Accent color of the title.
    pub accent_color_id: i32,
    /// Custom emoji for the background. 0 for none.
    pub background_custom_emoji_id: i64,
}

/// The sponsored messages of one chat.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SponsoredMessages {
    /// The messages, in the order to show them.
    pub messages: Vec<SponsoredData>,
    /// Minimum number of messages between two of them. 0 if only one shows, after all
    /// ordinary messages.
    pub messages_between: i32,
}

/// What `TDLib` answers to a report of a sponsored message.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SponsoredReport {
    /// The report arrived.
    Reported,
    /// The message is too old or not found.
    Failed,
    /// The user must choose an option, and the report must be sent again with it.
    ChooseOption {
        /// Title of the choice.
        title: String,
        /// The options as pairs of identifier and text.
        options: Vec<(String, String)>,
    },
    /// The server hid all sponsored messages for the user.
    AdsHidden,
    /// Only a Premium user can hide sponsored messages.
    PremiumRequired,
}

impl From<types::SponsoredMessage> for SponsoredData {
    fn from(message: types::SponsoredMessage) -> Self {
        let (text, media) = split_content(message.content);
        let sponsor = message.sponsor;
        Self {
            message_id: message.message_id,
            is_recommended: message.is_recommended,
            can_be_reported: message.can_be_reported,
            text,
            media,
            title: message.title,
            button_text: message.button_text,
            url: sponsor.url,
            photo_file_id: smallest_photo(sponsor.photo.as_ref()),
            sponsor_info: sponsor.info,
            additional_info: message.additional_info,
            accent_color_id: message.accent_color_id,
            background_custom_emoji_id: message.background_custom_emoji_id,
        }
    }
}

/// Splits a content into its text and a mark for the rest.
fn split_content(content: enums::MessageContent) -> (types::FormattedText, Option<Summary>) {
    use enums::MessageContent as Content;

    // The media mark has no caption: the caption is the text.
    match content {
        Content::MessageText(message) => (message.text, None),
        Content::MessagePhoto(message) => (
            message.caption,
            Some(Summary::Photo {
                caption: String::new(),
            }),
        ),
        Content::MessageVideo(message) => (
            message.caption,
            Some(Summary::Video {
                caption: String::new(),
            }),
        ),
        Content::MessageAnimation(message) => (message.caption, Some(Summary::Animation)),
        // The message must show also with a content that `TDLib` adds later.
        other => (
            types::FormattedText::default(),
            Some(message_summary(&other)),
        ),
    }
}

/// The avatar of the sponsor is small, so the smallest size is enough.
fn smallest_photo(photo: Option<&types::Photo>) -> i32 {
    photo
        .and_then(|photo| photo.sizes.iter().min_by_key(|size| size.width))
        .map_or(0, |size| size.photo.id)
}

impl From<enums::ReportSponsoredResult> for SponsoredReport {
    fn from(result: enums::ReportSponsoredResult) -> Self {
        use enums::ReportSponsoredResult as Answer;

        match result {
            Answer::Ok => Self::Reported,
            Answer::Failed => Self::Failed,
            Answer::OptionRequired(choice) => Self::ChooseOption {
                title: choice.title,
                options: choice
                    .options
                    .into_iter()
                    .map(|option| (option.id, option.text))
                    .collect(),
            },
            Answer::AdsHidden => Self::AdsHidden,
            Answer::PremiumRequired => Self::PremiumRequired,
        }
    }
}

/// Returns which sponsored message goes below which loaded message, as pairs of message
/// identifier and index of the sponsored message.
///
/// `loaded` has the identifiers of the loaded messages, the oldest first. `has_newer`
/// tells that the chat has messages after them. `anchor` is the newest message at the
/// time the sponsored messages arrived. `messages_between` is as in
/// [`SponsoredMessages`].
#[must_use]
pub fn sponsored_placements(
    loaded: &[i64],
    has_newer: bool,
    anchor: i64,
    messages_between: i32,
    count: usize,
) -> Vec<(i64, usize)> {
    let (Some(&newest), true) = (loaded.last(), count > 0) else {
        return Vec::new();
    };
    let step = usize::try_from(messages_between).unwrap_or_default();
    if step == 0 {
        // One message, after all ordinary messages.
        return if has_newer {
            Vec::new()
        } else {
            vec![(newest, 0)]
        };
    }
    let Some(first) = loaded.partition_point(|&id| id <= anchor).checked_sub(1) else {
        return Vec::new();
    };
    if has_newer && newest < anchor {
        return Vec::new();
    }
    loaded[first..]
        .iter()
        .step_by(step)
        .take(count)
        .enumerate()
        .map(|(index, &id)| (id, index))
        .collect()
}

/// Returns `true` if the address of a sponsored message opens without a question.
#[must_use]
pub fn opens_without_confirmation(url: &str) -> bool {
    web_parts(url).is_some_and(|(host, _)| {
        host == TRUSTED_SHORT_HOST
            || TRUSTED_HOSTS.iter().any(|trusted| {
                host.strip_suffix(trusted)
                    .is_some_and(|prefix| prefix.is_empty() || prefix.ends_with('.'))
            })
    })
}

/// Returns the username of a link such as `https://t.me/name`. `None` for all other
/// links, also for a link with a message or a parameter.
#[must_use]
pub fn public_username(url: &str) -> Option<&str> {
    let (host, rest) = web_parts(url)?;
    if !USERNAME_HOSTS.iter().any(|known| host == *known) {
        return None;
    }
    let name = rest.strip_prefix('/')?;
    let name = name.strip_suffix('/').unwrap_or(name);
    let is_username = (4..=32).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
    is_username.then_some(name)
}

/// Splits a web address into its lowercase host and the rest. `None` if the part before
/// the path is not a plain host name: user names, ports, and backslashes can hide the
/// real host.
fn web_parts(url: &str) -> Option<(String, &str)> {
    let address = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let end = address.find(['/', '?', '#']).unwrap_or(address.len());
    let (host, rest) = address.split_at(end);
    let is_plain = host
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-');
    is_plain.then(|| (host.to_ascii_lowercase(), rest))
}

impl Client {
    /// Returns the sponsored messages of a channel. A Premium user can get none.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn sponsored_messages(&self, chat_id: i64) -> Result<SponsoredMessages> {
        let enums::SponsoredMessages::SponsoredMessages(answer) =
            functions::get_chat_sponsored_messages(chat_id, self.id()).await?;
        Ok(SponsoredMessages {
            messages: answer.messages.into_iter().map(Into::into).collect(),
            messages_between: answer.messages_between,
        })
    }

    /// Tells `TDLib` that the user opened a sponsored message. A view of it goes with
    /// [`Client::view_messages`].
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn click_sponsored_message(&self, chat_id: i64, message_id: i64) -> Result<()> {
        // TODO(M5): pass `true` for a click on the media and for a fullscreen video.
        let (is_media_click, from_fullscreen) = (false, false);
        tracing::debug!(request = "clickChatSponsoredMessage", "sponsored message");
        functions::click_chat_sponsored_message(
            chat_id,
            message_id,
            is_media_click,
            from_fullscreen,
            self.id(),
        )
        .await
        .map_err(Error::from)
    }

    /// Reports a sponsored message. `option_id` is empty for the first request.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn report_sponsored_message(
        &self,
        chat_id: i64,
        message_id: i64,
        option_id: String,
    ) -> Result<SponsoredReport> {
        tracing::debug!(request = "reportChatSponsoredMessage", "sponsored message");
        let answer =
            functions::report_chat_sponsored_message(chat_id, message_id, option_id, self.id())
                .await?;
        Ok(answer.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn formatted(text: &str) -> types::FormattedText {
        types::FormattedText {
            text: text.to_owned(),
            entities: Vec::new(),
        }
    }

    fn tdlib_message(content: enums::MessageContent) -> types::SponsoredMessage {
        let size = |id, width| types::PhotoSize {
            r#type: String::new(),
            photo: types::File {
                id,
                ..types::File::default()
            },
            width,
            height: width,
            progressive_sizes: Vec::new(),
        };
        types::SponsoredMessage {
            message_id: 7,
            is_recommended: true,
            can_be_reported: true,
            content,
            sponsor: types::AdvertisementSponsor {
                url: "https://example.org".to_owned(),
                photo: Some(types::Photo {
                    has_stickers: false,
                    minithumbnail: None,
                    sizes: vec![size(2, 640), size(1, 160)],
                }),
                info: "Sponsor".to_owned(),
            },
            title: "Title".to_owned(),
            button_text: "Open".to_owned(),
            accent_color_id: 3,
            background_custom_emoji_id: 9,
            additional_info: "More".to_owned(),
        }
    }

    #[test]
    fn a_sponsored_text_message_keeps_its_fields() {
        let content = enums::MessageContent::MessageText(types::MessageText {
            text: formatted("Buy"),
            link_preview: None,
            link_preview_options: None,
        });
        assert_eq!(
            SponsoredData::from(tdlib_message(content)),
            SponsoredData {
                message_id: 7,
                is_recommended: true,
                can_be_reported: true,
                text: formatted("Buy"),
                media: None,
                title: "Title".to_owned(),
                button_text: "Open".to_owned(),
                url: "https://example.org".to_owned(),
                photo_file_id: 1,
                sponsor_info: "Sponsor".to_owned(),
                additional_info: "More".to_owned(),
                accent_color_id: 3,
                background_custom_emoji_id: 9,
            }
        );
    }

    #[test]
    fn an_unknown_content_still_gives_a_message() {
        let content = enums::MessageContent::MessageUnsupported;
        let data = SponsoredData::from(tdlib_message(content));
        assert_eq!(data.media, Some(Summary::Unsupported));
        assert_eq!(data.message_id, 7);
    }

    #[test]
    fn a_report_choice_keeps_its_options() {
        let choice = enums::ReportSponsoredResult::OptionRequired(
            types::ReportSponsoredResultOptionRequired {
                title: "Why?".to_owned(),
                options: vec![types::ReportOption {
                    id: "YQ==".to_owned(),
                    text: "Spam".to_owned(),
                }],
            },
        );
        assert_eq!(
            SponsoredReport::from(choice),
            SponsoredReport::ChooseOption {
                title: "Why?".to_owned(),
                options: vec![("YQ==".to_owned(), "Spam".to_owned())],
            }
        );
    }

    #[test]
    fn one_message_goes_after_all_messages_of_the_chat() {
        assert_eq!(sponsored_placements(&[1, 2], false, 1, 0, 3), [(2, 0)]);
        assert_eq!(sponsored_placements(&[1, 2], true, 1, 0, 3), []);
    }

    #[test]
    fn more_messages_keep_their_distance_after_the_anchor() {
        let loaded = [1, 2, 3, 4, 5, 6, 7];
        assert_eq!(
            sponsored_placements(&loaded, false, 2, 2, 3),
            [(2, 0), (4, 1), (6, 2)]
        );
        assert_eq!(
            sponsored_placements(&loaded, false, 2, 2, 2),
            [(2, 0), (4, 1)]
        );
        assert_eq!(sponsored_placements(&loaded, false, 7, 2, 3), [(7, 0)]);
    }

    #[test]
    fn nothing_is_placed_without_messages_or_outside_the_window() {
        assert_eq!(sponsored_placements(&[], false, 1, 0, 1), []);
        assert_eq!(sponsored_placements(&[1], false, 1, 0, 0), []);
        // The window is before or after the anchor.
        assert_eq!(sponsored_placements(&[1, 2], true, 9, 2, 1), []);
        assert_eq!(sponsored_placements(&[10, 11], false, 9, 2, 1), []);
    }

    #[test]
    fn only_telegram_hosts_open_without_a_question() {
        for url in [
            "https://t.me/name",
            "https://T.ME",
            "http://blog.telegram.org/x",
            "https://telesco.pe/a",
            "https://te.legra.ph/a",
            "https://fragment.com?x=1",
        ] {
            assert!(opens_without_confirmation(url), "{url}");
        }
        for url in [
            "https://example.org",
            "https://evilt.me",
            "https://t.me.evil.org",
            "https://t.me@evil.org",
            "https://evil.org\\.t.me",
            "https://x.telesco.pe",
            "tg://resolve?domain=name",
            "t.me/name",
        ] {
            assert!(!opens_without_confirmation(url), "{url}");
        }
    }

    #[test]
    fn a_username_link_has_one_path_part_and_no_parameter() {
        assert_eq!(public_username("https://t.me/durov"), Some("durov"));
        assert_eq!(public_username("https://telegram.me/durov/"), Some("durov"));
        for url in [
            "https://t.me/durov/12",
            "https://t.me/name_bot?start=1",
            "https://t.me/+invite",
            "https://example.org/durov",
            "https://t.me/",
        ] {
            assert_eq!(public_username(url), None, "{url}");
        }
    }
}
