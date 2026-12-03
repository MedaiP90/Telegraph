// SPDX-License-Identifier: GPL-3.0-or-later

//! The short form of a message content that the chat list shows.

use tdlib_rs::{enums, types};

/// Covers one UTF-16 unit of a spoiler.
const SPOILER_COVER: char = '▒';

/// What a message contains. The application gives it the translated words.
///
/// Texts, captions, and names are as `TDLib` sends them. Empty means "none".
#[derive(Clone, Debug, Default, Eq, PartialEq)]
#[expect(missing_docs, reason = "the variant names are the content types")]
pub enum Summary {
    Text(String),
    Photo {
        caption: String,
    },
    Video {
        caption: String,
    },
    Voice,
    VideoNote,
    Sticker {
        emoji: String,
    },
    Animation,
    Document {
        name: String,
    },
    Audio {
        title: String,
    },
    Location,
    Contact {
        name: String,
    },
    Poll {
        question: String,
    },
    Dice {
        emoji: String,
    },
    Game {
        title: String,
    },
    Invoice,
    Call {
        kind: CallKind,
        /// Length of the call in seconds.
        duration: i32,
    },
    Service(ServiceKind),
    #[default]
    Unsupported,
}

/// Type of a call.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[expect(missing_docs, reason = "the variant names are the call types")]
pub enum CallKind {
    Voice,
    Video,
    /// Nobody answered. For an outgoing call, the account cancelled it.
    MissedVoice,
    MissedVideo,
}

/// Event that Telegram records as a message.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[expect(missing_docs, reason = "the variant names are the events")]
pub enum ServiceKind {
    GroupCreated,
    TitleChanged,
    PhotoChanged,
    PhotoRemoved,
    MembersAdded,
    MemberRemoved,
    MemberJoined,
    OwnerChanged,
    GroupUpgraded,
    MessagePinned,
    ScreenshotTaken,
    BackgroundChanged,
    ThemeChanged,
    AutoDeleteChanged,
    ChatBoosted,
    TopicChanged,
    VideoChat,
    ContactJoined,
    ExpiredMedia,
    Gift,
    Giveaway,
    Payment,
}

/// Returns the summary of a message content. It hides the text of spoilers.
#[must_use]
pub fn message_summary(content: &enums::MessageContent) -> Summary {
    use enums::MessageContent as Content;

    match content {
        Content::MessageText(message) => Summary::Text(visible_text(&message.text)),
        Content::MessageAnimatedEmoji(message) => Summary::Text(message.emoji.clone()),
        Content::MessagePhoto(message) => Summary::Photo {
            caption: visible_text(&message.caption),
        },
        Content::MessageVideo(message) => Summary::Video {
            caption: visible_text(&message.caption),
        },
        Content::MessageVoiceNote(_) => Summary::Voice,
        Content::MessageVideoNote(_) => Summary::VideoNote,
        Content::MessageSticker(message) => Summary::Sticker {
            emoji: message.sticker.emoji.clone(),
        },
        Content::MessageAnimation(_) => Summary::Animation,
        Content::MessageDocument(message) => Summary::Document {
            name: message.document.file_name.clone(),
        },
        Content::MessageAudio(message) => Summary::Audio {
            title: audio_title(&message.audio),
        },
        Content::MessageLocation(_) | Content::MessageVenue(_) => Summary::Location,
        Content::MessageContact(message) => Summary::Contact {
            name: contact_name(&message.contact),
        },
        Content::MessagePoll(message) => Summary::Poll {
            question: visible_text(&message.poll.question),
        },
        Content::MessageDice(message) => Summary::Dice {
            emoji: message.emoji.clone(),
        },
        Content::MessageGame(message) => Summary::Game {
            title: message.game.title.clone(),
        },
        Content::MessageInvoice(_) => Summary::Invoice,
        Content::MessageCall(message) => call_summary(message),
        other => service_kind(other).map_or(Summary::Unsupported, Summary::Service),
    }
}

fn call_summary(call: &types::MessageCall) -> Summary {
    let missed = matches!(
        call.discard_reason,
        enums::CallDiscardReason::Missed | enums::CallDiscardReason::Declined
    );
    let kind = match (call.is_video, missed) {
        (false, false) => CallKind::Voice,
        (true, false) => CallKind::Video,
        (false, true) => CallKind::MissedVoice,
        (true, true) => CallKind::MissedVideo,
    };
    Summary::Call {
        kind,
        duration: call.duration,
    }
}

fn service_kind(content: &enums::MessageContent) -> Option<ServiceKind> {
    use enums::MessageContent as Content;

    let kind = match content {
        Content::MessageBasicGroupChatCreate(_) | Content::MessageSupergroupChatCreate(_) => {
            ServiceKind::GroupCreated
        }
        Content::MessageChatChangeTitle(_) => ServiceKind::TitleChanged,
        Content::MessageChatChangePhoto(_) => ServiceKind::PhotoChanged,
        Content::MessageChatDeletePhoto => ServiceKind::PhotoRemoved,
        Content::MessageChatAddMembers(_) => ServiceKind::MembersAdded,
        Content::MessageChatDeleteMember(_) => ServiceKind::MemberRemoved,
        Content::MessageChatJoinByLink | Content::MessageChatJoinByRequest => {
            ServiceKind::MemberJoined
        }
        Content::MessageChatOwnerChanged(_) | Content::MessageChatOwnerLeft(_) => {
            ServiceKind::OwnerChanged
        }
        Content::MessageChatUpgradeTo(_) | Content::MessageChatUpgradeFrom(_) => {
            ServiceKind::GroupUpgraded
        }
        Content::MessagePinMessage(_) => ServiceKind::MessagePinned,
        Content::MessageScreenshotTaken => ServiceKind::ScreenshotTaken,
        Content::MessageChatSetBackground(_) => ServiceKind::BackgroundChanged,
        Content::MessageChatSetTheme(_) => ServiceKind::ThemeChanged,
        Content::MessageChatSetMessageAutoDeleteTime(_) => ServiceKind::AutoDeleteChanged,
        Content::MessageChatBoost(_) => ServiceKind::ChatBoosted,
        Content::MessageForumTopicCreated(_)
        | Content::MessageForumTopicEdited(_)
        | Content::MessageForumTopicIsClosedToggled(_)
        | Content::MessageForumTopicIsHiddenToggled(_) => ServiceKind::TopicChanged,
        Content::MessageVideoChatScheduled(_)
        | Content::MessageVideoChatStarted(_)
        | Content::MessageVideoChatEnded(_)
        | Content::MessageInviteVideoChatParticipants(_)
        | Content::MessageGroupCall(_) => ServiceKind::VideoChat,
        Content::MessageContactRegistered => ServiceKind::ContactJoined,
        Content::MessageExpiredPhoto
        | Content::MessageExpiredVideo
        | Content::MessageExpiredVideoNote
        | Content::MessageExpiredVoiceNote => ServiceKind::ExpiredMedia,
        Content::MessageGift(_)
        | Content::MessageUpgradedGift(_)
        | Content::MessageGiftedPremium(_)
        | Content::MessageGiftedStars(_)
        | Content::MessageGiftedTon(_) => ServiceKind::Gift,
        Content::MessageGiveaway(_)
        | Content::MessageGiveawayCreated(_)
        | Content::MessageGiveawayCompleted(_)
        | Content::MessageGiveawayWinners(_)
        | Content::MessageGiveawayPrizeStars(_)
        | Content::MessagePremiumGiftCode(_) => ServiceKind::Giveaway,
        Content::MessagePaymentSuccessful(_)
        | Content::MessagePaymentSuccessfulBot(_)
        | Content::MessagePaymentRefunded(_) => ServiceKind::Payment,
        _ => return None,
    };
    Some(kind)
}

fn audio_title(audio: &types::Audio) -> String {
    if audio.title.is_empty() {
        audio.file_name.clone()
    } else {
        audio.title.clone()
    }
}

fn contact_name(contact: &types::Contact) -> String {
    format!("{} {}", contact.first_name, contact.last_name)
        .trim()
        .to_owned()
}

/// Returns the text with each spoiler covered. `TDLib` counts offsets in UTF-16 units.
fn visible_text(formatted: &types::FormattedText) -> String {
    let spoilers: Vec<_> = formatted
        .entities
        .iter()
        .filter(|entity| matches!(entity.r#type, enums::TextEntityType::Spoiler))
        .map(|entity| entity.offset..entity.offset + entity.length)
        .collect();
    if spoilers.is_empty() {
        return formatted.text.clone();
    }
    let mut offset = 0;
    formatted
        .text
        .chars()
        .map(|character| {
            let hidden = spoilers.iter().any(|spoiler| spoiler.contains(&offset));
            offset += if character.len_utf16() == 1 { 1 } else { 2 };
            if hidden { SPOILER_COVER } else { character }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn summary(content: Value) -> Summary {
        message_summary(&serde_json::from_value(content).unwrap())
    }

    fn text(value: &str) -> Value {
        json!({ "text": value, "entities": [] })
    }

    fn file() -> Value {
        json!({
            "id": 1, "size": 0, "expected_size": 0,
            "local": {
                "path": "", "can_be_downloaded": true, "can_be_deleted": false,
                "is_downloading_active": false, "is_downloading_completed": false,
                "download_offset": 0, "downloaded_prefix_size": 0, "downloaded_size": 0
            },
            "remote": {
                "id": "", "unique_id": "", "is_uploading_active": false,
                "is_uploading_completed": false, "uploaded_size": 0
            }
        })
    }

    fn photo() -> Value {
        json!({ "has_stickers": false, "sizes": [] })
    }

    fn location() -> Value {
        json!({ "latitude": 0.0, "longitude": 0.0, "horizontal_accuracy": 0.0 })
    }

    fn audio(title: &str) -> Value {
        json!({
            "@type": "messageAudio",
            "caption": text(""),
            "audio": {
                "duration": 1, "title": title, "performer": "", "file_name": "song.mp3",
                "mime_type": "", "external_album_covers": [], "audio": file()
            }
        })
    }

    fn call(is_video: bool, reason: &str) -> Value {
        json!({
            "@type": "messageCall", "is_video": is_video, "duration": 5,
            "discard_reason": { "@type": reason }
        })
    }

    #[test]
    fn text_and_captions() {
        assert_eq!(
            summary(json!({ "@type": "messageText", "text": text("Hi") })),
            Summary::Text("Hi".to_owned())
        );
        assert_eq!(
            summary(json!({
                "@type": "messagePhoto", "photo": photo(), "caption": text("Sea"),
                "show_caption_above_media": false, "has_spoiler": false, "is_secret": false
            })),
            Summary::Photo {
                caption: "Sea".to_owned()
            }
        );
        assert_eq!(
            summary(json!({
                "@type": "messageVideo",
                "video": {
                    "duration": 1, "width": 1, "height": 1, "file_name": "", "mime_type": "",
                    "has_stickers": false, "supports_streaming": false, "video": file()
                },
                "alternative_videos": [], "storyboards": [], "start_timestamp": 0,
                "caption": text(""), "show_caption_above_media": false,
                "has_spoiler": false, "is_secret": false
            })),
            Summary::Video {
                caption: String::new()
            }
        );
    }

    #[test]
    fn media_without_text() {
        let voice = json!({
            "@type": "messageVoiceNote", "caption": text(""), "is_listened": false,
            "voice_note": { "duration": 1, "waveform": "", "mime_type": "", "voice": file() }
        });
        assert_eq!(summary(voice), Summary::Voice);
        let video_note = json!({
            "@type": "messageVideoNote", "is_viewed": false, "is_secret": false,
            "video_note": { "duration": 1, "waveform": "", "length": 1, "video": file() }
        });
        assert_eq!(summary(video_note), Summary::VideoNote);
        let animation = json!({
            "@type": "messageAnimation", "caption": text(""),
            "show_caption_above_media": false, "has_spoiler": false, "is_secret": false,
            "animation": {
                "duration": 1, "width": 1, "height": 1, "file_name": "", "mime_type": "",
                "has_stickers": false, "animation": file()
            }
        });
        assert_eq!(summary(animation), Summary::Animation);
    }

    #[test]
    fn sticker_and_document_keep_their_name() {
        let sticker = json!({
            "@type": "messageSticker", "is_premium": false,
            "sticker": {
                "id": "1", "set_id": "0", "width": 1, "height": 1, "emoji": "😀",
                "format": { "@type": "stickerFormatWebp" },
                "full_type": { "@type": "stickerFullTypeRegular" },
                "sticker": file()
            }
        });
        assert_eq!(
            summary(sticker),
            Summary::Sticker {
                emoji: "😀".to_owned()
            }
        );
        let document = json!({
            "@type": "messageDocument", "caption": text(""),
            "document": { "file_name": "a.pdf", "mime_type": "", "document": file() }
        });
        assert_eq!(
            summary(document),
            Summary::Document {
                name: "a.pdf".to_owned()
            }
        );
    }

    #[test]
    fn audio_uses_the_file_name_without_a_title() {
        for (title, expected) in [("Song", "Song"), ("", "song.mp3")] {
            assert_eq!(
                summary(audio(title)),
                Summary::Audio {
                    title: expected.to_owned()
                }
            );
        }
    }

    #[test]
    fn place_and_contact() {
        let place = json!({
            "@type": "messageLocation", "location": location(), "live_period": 0,
            "expires_in": 0, "heading": 0, "proximity_alert_radius": 0
        });
        assert_eq!(summary(place), Summary::Location);
        let venue = json!({
            "@type": "messageVenue",
            "venue": {
                "location": location(), "title": "", "address": "", "provider": "",
                "id": "", "type": ""
            }
        });
        assert_eq!(summary(venue), Summary::Location);
        let contact = json!({
            "@type": "messageContact",
            "contact": {
                "phone_number": "", "first_name": "Ada", "last_name": "", "vcard": "",
                "user_id": 0
            }
        });
        assert_eq!(
            summary(contact),
            Summary::Contact {
                name: "Ada".to_owned()
            }
        );
    }

    #[test]
    fn poll_dice_game_and_invoice() {
        let poll = json!({
            "@type": "messagePoll",
            "poll": {
                "id": "1", "question": text("Tea?"), "options": [], "total_voter_count": 0,
                "recent_voter_ids": [], "is_anonymous": true,
                "type": { "@type": "pollTypeRegular", "allow_multiple_answers": false },
                "open_period": 0, "close_date": 0, "is_closed": false
            }
        });
        assert_eq!(
            summary(poll),
            Summary::Poll {
                question: "Tea?".to_owned()
            }
        );
        let dice = json!({
            "@type": "messageDice", "emoji": "🎲", "value": 0,
            "success_animation_frame_number": 0
        });
        assert_eq!(
            summary(dice),
            Summary::Dice {
                emoji: "🎲".to_owned()
            }
        );
        let game = json!({
            "@type": "messageGame",
            "game": {
                "id": "1", "short_name": "", "title": "Chess", "text": text(""),
                "description": "", "photo": photo()
            }
        });
        assert_eq!(
            summary(game),
            Summary::Game {
                title: "Chess".to_owned()
            }
        );
        let invoice = json!({
            "@type": "messageInvoice",
            "product_info": { "title": "", "description": text("") },
            "currency": "EUR", "total_amount": 1, "start_parameter": "", "is_test": true,
            "need_shipping_address": false, "receipt_message_id": 0,
            "paid_media_caption": text("")
        });
        assert_eq!(summary(invoice), Summary::Invoice);
    }

    #[test]
    fn each_call_type() {
        for (is_video, reason, kind) in [
            (false, "callDiscardReasonHungUp", CallKind::Voice),
            (true, "callDiscardReasonEmpty", CallKind::Video),
            (false, "callDiscardReasonMissed", CallKind::MissedVoice),
            (true, "callDiscardReasonDeclined", CallKind::MissedVideo),
        ] {
            assert_eq!(
                summary(call(is_video, reason)),
                Summary::Call { kind, duration: 5 }
            );
        }
    }

    #[test]
    fn service_messages_and_unsupported_content() {
        assert_eq!(
            summary(json!({ "@type": "messagePinMessage", "message_id": 1 })),
            Summary::Service(ServiceKind::MessagePinned)
        );
        assert_eq!(
            summary(json!({ "@type": "messageExpiredPhoto" })),
            Summary::Service(ServiceKind::ExpiredMedia)
        );
        assert_eq!(
            summary(json!({ "@type": "messageUnsupported" })),
            Summary::Unsupported
        );
    }

    #[test]
    fn spoilers_are_covered_by_utf16_offset() {
        // The emoji takes two UTF-16 units, so the spoiler starts at 3.
        let content = json!({
            "@type": "messageText",
            "text": {
                "text": "😀 no yes",
                "entities": [
                    { "offset": 3, "length": 2, "type": { "@type": "textEntityTypeSpoiler" } }
                ]
            }
        });
        assert_eq!(summary(content), Summary::Text("😀 ▒▒ yes".to_owned()));
    }
}
