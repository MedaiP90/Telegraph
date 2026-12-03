// SPDX-License-Identifier: GPL-3.0-or-later

//! Events that Telegram records as messages.

use tdlib_rs::{enums, types};

use crate::model::chat::MessageSender;

/// One event, with the values that its text needs. The sender of the message did it.
///
/// Names, titles, and texts are as `TDLib` sends them.
#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(missing_docs, reason = "the variant names are the events")]
pub enum ServiceKind {
    Chat(ChatEvent),
    Member(MemberEvent),
    Topic(TopicEvent),
    Call(CallEvent),
    ProfilePhotoSuggested,
    BirthdateSuggested,
    Custom {
        text: String,
    },
    Bot(BotEvent),
    Payment(PaymentEvent),
    Gift(GiftEvent),
    ChecklistTasksChanged,
    ChecklistTasksAdded {
        count: usize,
    },
    Post(PostEvent),
    ProximityAlert {
        traveler: MessageSender,
        watcher: MessageSender,
        meters: i32,
    },
    Expired(ExpiredMedia),
}

/// A change of the chat or of its settings.
#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(missing_docs, reason = "the variant names are the events")]
pub enum ChatEvent {
    GroupCreated {
        title: String,
    },
    TitleChanged {
        title: String,
    },
    PhotoChanged,
    PhotoRemoved,
    UpgradedToSupergroup,
    UpgradedFromGroup {
        title: String,
    },
    MessagePinned,
    ScreenshotTaken,
    BackgroundChanged,
    ThemeChanged,
    ThemeReset,
    /// 0 seconds means that the timer is off.
    AutoDeleteChanged {
        seconds: u32,
    },
    ChatBoosted,
}

/// A change of who is in the chat or on Telegram.
#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(missing_docs, reason = "the variant names are the events")]
pub enum MemberEvent {
    MembersAdded {
        user_ids: Vec<i64>,
    },
    JoinedByLink,
    JoinedByRequest,
    MemberRemoved {
        user_id: i64,
    },
    /// `new_owner_id` is 0 if nobody gets the chat.
    OwnerLeft {
        new_owner_id: i64,
    },
    OwnerChanged {
        new_owner_id: i64,
    },
    ContactJoined,
}

/// A change of a forum topic.
#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(missing_docs, reason = "the variant names are the events")]
pub enum TopicEvent {
    TopicCreated { name: String },
    TopicRenamed { name: String },
    TopicIconChanged,
    TopicClosed,
    TopicReopened,
    TopicHidden,
    TopicShown,
}

/// A video chat or a group call.
#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(missing_docs, reason = "the variant names are the events")]
pub enum CallEvent {
    VideoChatScheduled,
    VideoChatStarted,
    VideoChatEnded,
    VideoChatInvitation { user_ids: Vec<i64> },
    GroupCall { was_missed: bool },
}

/// A gift or a giveaway.
#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(missing_docs, reason = "the variant names are the events")]
pub enum GiftEvent {
    PremiumGifted,
    PremiumGiftCode,
    GiveawayStarted,
    Giveaway,
    GiveawayEnded { winner_count: i32 },
    GiveawayStarPrize { star_count: i64 },
    StarsGifted { star_count: i64 },
    ToncoinGifted,
    GiftSent,
    UniqueGiftSent,
    GiftRefunded,
    GiftOffer,
    GiftOfferRejected,
}

/// A payment or a price.
#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(missing_docs, reason = "the variant names are the events")]
pub enum PaymentEvent {
    PaymentSent,
    PaymentRefunded,
    PaidMessagesRefunded {
        star_count: i64,
    },
    /// 0 stars means that messages are free.
    MessagePriceChanged {
        star_count: i64,
    },
    DirectMessagesDisabled,
}

/// The state of a suggested post.
#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(missing_docs, reason = "the variant names are the events")]
pub enum PostEvent {
    SuggestedPostApprovalFailed,
    SuggestedPostApproved,
    SuggestedPostDeclined,
    SuggestedPostPaid,
    SuggestedPostRefunded,
}

/// Something that the sender gave to a bot, or did with it.
#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(missing_docs, reason = "the variant names are the events")]
pub enum BotEvent {
    GameScored { score: i32 },
    UsersShared { count: usize },
    ChatShared,
    BotAllowed,
    WebAppDataSent { button_text: String },
    PassportDataSent,
}

/// A media that can no longer be opened.
#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(missing_docs, reason = "the variant names are the events")]
pub enum ExpiredMedia {
    PhotoExpired,
    VideoExpired,
    VideoNoteExpired,
    VoiceNoteExpired,
}

/// Returns the event of a service content. `None` for a content that a bubble shows.
///
/// A new content type of `TDLib` does not compile until this function names it.
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "a lookup table: one match lets the compiler check every content type"
)]
pub fn service_kind(content: &enums::MessageContent) -> Option<ServiceKind> {
    use ServiceKind as Kind;
    use enums::MessageContent as Content;

    let kind = match content {
        Content::MessageBasicGroupChatCreate(created) => Kind::Chat(ChatEvent::GroupCreated {
            title: created.title.clone(),
        }),
        Content::MessageSupergroupChatCreate(created) => Kind::Chat(ChatEvent::GroupCreated {
            title: created.title.clone(),
        }),
        Content::MessageChatChangeTitle(change) => Kind::Chat(ChatEvent::TitleChanged {
            title: change.title.clone(),
        }),
        Content::MessageChatChangePhoto(_) => Kind::Chat(ChatEvent::PhotoChanged),
        Content::MessageChatDeletePhoto => Kind::Chat(ChatEvent::PhotoRemoved),
        Content::MessageChatAddMembers(added) => Kind::Member(MemberEvent::MembersAdded {
            user_ids: added.member_user_ids.clone(),
        }),
        Content::MessageChatJoinByLink => Kind::Member(MemberEvent::JoinedByLink),
        Content::MessageChatJoinByRequest => Kind::Member(MemberEvent::JoinedByRequest),
        Content::MessageChatDeleteMember(removed) => Kind::Member(MemberEvent::MemberRemoved {
            user_id: removed.user_id,
        }),
        Content::MessageChatOwnerLeft(left) => Kind::Member(MemberEvent::OwnerLeft {
            new_owner_id: left.new_owner_user_id,
        }),
        Content::MessageChatOwnerChanged(change) => Kind::Member(MemberEvent::OwnerChanged {
            new_owner_id: change.new_owner_user_id,
        }),
        Content::MessageChatUpgradeTo(_) => Kind::Chat(ChatEvent::UpgradedToSupergroup),
        Content::MessageChatUpgradeFrom(upgrade) => Kind::Chat(ChatEvent::UpgradedFromGroup {
            title: upgrade.title.clone(),
        }),
        Content::MessagePinMessage(_) => Kind::Chat(ChatEvent::MessagePinned),
        Content::MessageScreenshotTaken => Kind::Chat(ChatEvent::ScreenshotTaken),
        Content::MessageChatSetBackground(_) => Kind::Chat(ChatEvent::BackgroundChanged),
        Content::MessageChatSetTheme(change) if change.theme.is_none() => {
            Kind::Chat(ChatEvent::ThemeReset)
        }
        Content::MessageChatSetTheme(_) => Kind::Chat(ChatEvent::ThemeChanged),
        Content::MessageChatSetMessageAutoDeleteTime(change) => {
            Kind::Chat(ChatEvent::AutoDeleteChanged {
                seconds: u32::try_from(change.message_auto_delete_time).unwrap_or_default(),
            })
        }
        Content::MessageChatBoost(_) => Kind::Chat(ChatEvent::ChatBoosted),
        Content::MessageForumTopicCreated(topic) => Kind::Topic(TopicEvent::TopicCreated {
            name: topic.name.clone(),
        }),
        Content::MessageForumTopicEdited(edit) => topic_edit(edit),
        Content::MessageForumTopicIsClosedToggled(toggle) => {
            if toggle.is_closed {
                Kind::Topic(TopicEvent::TopicClosed)
            } else {
                Kind::Topic(TopicEvent::TopicReopened)
            }
        }
        Content::MessageForumTopicIsHiddenToggled(toggle) => {
            if toggle.is_hidden {
                Kind::Topic(TopicEvent::TopicHidden)
            } else {
                Kind::Topic(TopicEvent::TopicShown)
            }
        }
        Content::MessageVideoChatScheduled(_) => Kind::Call(CallEvent::VideoChatScheduled),
        Content::MessageVideoChatStarted(_) => Kind::Call(CallEvent::VideoChatStarted),
        Content::MessageVideoChatEnded(_) => Kind::Call(CallEvent::VideoChatEnded),
        Content::MessageInviteVideoChatParticipants(invite) => {
            Kind::Call(CallEvent::VideoChatInvitation {
                user_ids: invite.user_ids.clone(),
            })
        }
        Content::MessageGroupCall(call) => Kind::Call(CallEvent::GroupCall {
            was_missed: call.was_missed,
        }),
        Content::MessageSuggestProfilePhoto(_) => Kind::ProfilePhotoSuggested,
        Content::MessageSuggestBirthdate(_) => Kind::BirthdateSuggested,
        Content::MessageCustomServiceAction(action) => Kind::Custom {
            text: action.text.clone(),
        },
        Content::MessageGameScore(game) => Kind::Bot(BotEvent::GameScored { score: game.score }),
        Content::MessagePaymentSuccessful(_) | Content::MessagePaymentSuccessfulBot(_) => {
            Kind::Payment(PaymentEvent::PaymentSent)
        }
        Content::MessagePaymentRefunded(_) => Kind::Payment(PaymentEvent::PaymentRefunded),
        Content::MessageGiftedPremium(_) => Kind::Gift(GiftEvent::PremiumGifted),
        Content::MessagePremiumGiftCode(_) => Kind::Gift(GiftEvent::PremiumGiftCode),
        Content::MessageGiveawayCreated(_) => Kind::Gift(GiftEvent::GiveawayStarted),
        Content::MessageGiveaway(_) => Kind::Gift(GiftEvent::Giveaway),
        Content::MessageGiveawayCompleted(giveaway) => Kind::Gift(GiftEvent::GiveawayEnded {
            winner_count: giveaway.winner_count,
        }),
        Content::MessageGiveawayWinners(giveaway) => Kind::Gift(GiftEvent::GiveawayEnded {
            winner_count: giveaway.winner_count,
        }),
        Content::MessageGiveawayPrizeStars(prize) => Kind::Gift(GiftEvent::GiveawayStarPrize {
            star_count: prize.star_count,
        }),
        Content::MessageGiftedStars(gift) => Kind::Gift(GiftEvent::StarsGifted {
            star_count: gift.star_count,
        }),
        Content::MessageGiftedTon(_) => Kind::Gift(GiftEvent::ToncoinGifted),
        Content::MessageGift(_) => Kind::Gift(GiftEvent::GiftSent),
        Content::MessageUpgradedGift(_) => Kind::Gift(GiftEvent::UniqueGiftSent),
        Content::MessageRefundedUpgradedGift(_) => Kind::Gift(GiftEvent::GiftRefunded),
        Content::MessageUpgradedGiftPurchaseOffer(_) => Kind::Gift(GiftEvent::GiftOffer),
        Content::MessageUpgradedGiftPurchaseOfferRejected(_) => {
            Kind::Gift(GiftEvent::GiftOfferRejected)
        }
        Content::MessagePaidMessagesRefunded(refund) => {
            Kind::Payment(PaymentEvent::PaidMessagesRefunded {
                star_count: refund.star_count,
            })
        }
        Content::MessagePaidMessagePriceChanged(price) => {
            Kind::Payment(PaymentEvent::MessagePriceChanged {
                star_count: price.paid_message_star_count,
            })
        }
        Content::MessageDirectMessagePriceChanged(price) => direct_message_price(price),
        Content::MessageChecklistTasksDone(_) => Kind::ChecklistTasksChanged,
        Content::MessageChecklistTasksAdded(added) => Kind::ChecklistTasksAdded {
            count: added.tasks.len(),
        },
        Content::MessageSuggestedPostApprovalFailed(_) => {
            Kind::Post(PostEvent::SuggestedPostApprovalFailed)
        }
        Content::MessageSuggestedPostApproved(_) => Kind::Post(PostEvent::SuggestedPostApproved),
        Content::MessageSuggestedPostDeclined(_) => Kind::Post(PostEvent::SuggestedPostDeclined),
        Content::MessageSuggestedPostPaid(_) => Kind::Post(PostEvent::SuggestedPostPaid),
        Content::MessageSuggestedPostRefunded(_) => Kind::Post(PostEvent::SuggestedPostRefunded),
        Content::MessageContactRegistered => Kind::Member(MemberEvent::ContactJoined),
        Content::MessageUsersShared(shared) => Kind::Bot(BotEvent::UsersShared {
            count: shared.users.len(),
        }),
        Content::MessageChatShared(_) => Kind::Bot(BotEvent::ChatShared),
        Content::MessageBotWriteAccessAllowed(_) => Kind::Bot(BotEvent::BotAllowed),
        Content::MessageWebAppDataSent(data) => Kind::Bot(BotEvent::WebAppDataSent {
            button_text: data.button_text.clone(),
        }),
        Content::MessagePassportDataSent(_) => Kind::Bot(BotEvent::PassportDataSent),
        Content::MessageProximityAlertTriggered(alert) => Kind::ProximityAlert {
            traveler: MessageSender::from(&alert.traveler_id),
            watcher: MessageSender::from(&alert.watcher_id),
            meters: alert.distance,
        },
        Content::MessageExpiredPhoto => Kind::Expired(ExpiredMedia::PhotoExpired),
        Content::MessageExpiredVideo => Kind::Expired(ExpiredMedia::VideoExpired),
        Content::MessageExpiredVideoNote => Kind::Expired(ExpiredMedia::VideoNoteExpired),
        Content::MessageExpiredVoiceNote => Kind::Expired(ExpiredMedia::VoiceNoteExpired),
        // A bubble shows these. A call gets its own bubble with the calls (M14).
        Content::MessageText(_)
        | Content::MessageAnimation(_)
        | Content::MessageAudio(_)
        | Content::MessageDocument(_)
        | Content::MessagePaidMedia(_)
        | Content::MessagePhoto(_)
        | Content::MessageSticker(_)
        | Content::MessageVideo(_)
        | Content::MessageVideoNote(_)
        | Content::MessageVoiceNote(_)
        | Content::MessageLocation(_)
        | Content::MessageVenue(_)
        | Content::MessageContact(_)
        | Content::MessageAnimatedEmoji(_)
        | Content::MessageDice(_)
        | Content::MessageGame(_)
        | Content::MessagePoll(_)
        | Content::MessageStakeDice(_)
        | Content::MessageStory(_)
        | Content::MessageChecklist(_)
        | Content::MessageInvoice(_)
        | Content::MessageCall(_)
        | Content::MessageUnsupported => return None,
    };
    Some(kind)
}

/// `TDLib` sends an empty name if only the icon changed.
fn topic_edit(edit: &types::MessageForumTopicEdited) -> ServiceKind {
    if edit.name.is_empty() {
        ServiceKind::Topic(TopicEvent::TopicIconChanged)
    } else {
        ServiceKind::Topic(TopicEvent::TopicRenamed {
            name: edit.name.clone(),
        })
    }
}

fn direct_message_price(price: &types::MessageDirectMessagePriceChanged) -> ServiceKind {
    if price.is_enabled {
        ServiceKind::Payment(PaymentEvent::MessagePriceChanged {
            star_count: price.paid_message_star_count,
        })
    } else {
        ServiceKind::Payment(PaymentEvent::DirectMessagesDisabled)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn kind(content: Value) -> Option<ServiceKind> {
        service_kind(&serde_json::from_value(content).unwrap())
    }

    #[test]
    fn contents_without_fields() {
        use ServiceKind as Kind;
        for (name, expected) in [
            (
                "messageChatDeletePhoto",
                Kind::Chat(ChatEvent::PhotoRemoved),
            ),
            (
                "messageChatJoinByLink",
                Kind::Member(MemberEvent::JoinedByLink),
            ),
            (
                "messageChatJoinByRequest",
                Kind::Member(MemberEvent::JoinedByRequest),
            ),
            (
                "messageScreenshotTaken",
                Kind::Chat(ChatEvent::ScreenshotTaken),
            ),
            (
                "messageContactRegistered",
                Kind::Member(MemberEvent::ContactJoined),
            ),
            (
                "messageExpiredPhoto",
                Kind::Expired(ExpiredMedia::PhotoExpired),
            ),
            (
                "messageExpiredVideo",
                Kind::Expired(ExpiredMedia::VideoExpired),
            ),
            (
                "messageExpiredVideoNote",
                Kind::Expired(ExpiredMedia::VideoNoteExpired),
            ),
            (
                "messageExpiredVoiceNote",
                Kind::Expired(ExpiredMedia::VoiceNoteExpired),
            ),
        ] {
            assert_eq!(kind(json!({ "@type": name })), Some(expected), "{name}");
        }
    }

    #[test]
    fn contents_keep_the_values_of_their_text() {
        use ServiceKind as Kind;
        let title = || "News".to_owned();
        for (content, expected) in [
            (
                json!({ "@type": "messageSupergroupChatCreate", "title": "News" }),
                Kind::Chat(ChatEvent::GroupCreated { title: title() }),
            ),
            (
                json!({ "@type": "messageChatChangeTitle", "title": "News" }),
                Kind::Chat(ChatEvent::TitleChanged { title: title() }),
            ),
            (
                json!({ "@type": "messageChatAddMembers", "member_user_ids": [2, 3] }),
                Kind::Member(MemberEvent::MembersAdded {
                    user_ids: vec![2, 3],
                }),
            ),
            (
                json!({ "@type": "messageChatDeleteMember", "user_id": 2 }),
                Kind::Member(MemberEvent::MemberRemoved { user_id: 2 }),
            ),
            (
                json!({ "@type": "messagePinMessage", "message_id": 1 }),
                Kind::Chat(ChatEvent::MessagePinned),
            ),
            (
                json!({
                    "@type": "messageChatSetMessageAutoDeleteTime",
                    "message_auto_delete_time": 60, "from_user_id": 0
                }),
                Kind::Chat(ChatEvent::AutoDeleteChanged { seconds: 60 }),
            ),
            (
                json!({ "@type": "messageChatSetTheme" }),
                Kind::Chat(ChatEvent::ThemeReset),
            ),
            (
                json!({ "@type": "messageForumTopicIsClosedToggled", "is_closed": false }),
                Kind::Topic(TopicEvent::TopicReopened),
            ),
            (
                json!({ "@type": "messageCustomServiceAction", "text": "News" }),
                Kind::Custom { text: title() },
            ),
            (
                json!({
                    "@type": "messageProximityAlertTriggered",
                    "traveler_id": { "@type": "messageSenderUser", "user_id": 2 },
                    "watcher_id": { "@type": "messageSenderChat", "chat_id": 3 },
                    "distance": 100
                }),
                Kind::ProximityAlert {
                    traveler: MessageSender::User(2),
                    watcher: MessageSender::Chat(3),
                    meters: 100,
                },
            ),
        ] {
            assert_eq!(kind(content), Some(expected));
        }
    }

    #[test]
    fn a_bubble_content_is_not_a_service() {
        let text = json!({ "@type": "messageText", "text": { "text": "Hi", "entities": [] } });
        assert_eq!(kind(text), None);
        assert_eq!(kind(json!({ "@type": "messageUnsupported" })), None);
    }
}
