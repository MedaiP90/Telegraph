// SPDX-License-Identifier: GPL-3.0-or-later

//! The translated text of a message summary.

use gettextrs::gettext;
use telegraph_core::{
    BotEvent, CallKind, ChatEvent, GiftEvent, MemberEvent, PaymentEvent, ServiceKind, Summary,
};

/// Returns the text of the summary. `is_outgoing` tells if the account sent the message.
pub fn summary_text(summary: &Summary, is_outgoing: bool) -> String {
    match summary {
        Summary::Text(text) => text.clone(),
        Summary::Photo { caption } => with_detail(gettext("Photo"), caption),
        Summary::Video { caption } => with_detail(gettext("Video"), caption),
        Summary::Voice => gettext("Voice message"),
        Summary::VideoNote => gettext("Video message"),
        Summary::Sticker { emoji } => with_emoji(emoji, gettext("Sticker")),
        // Translators: an animated picture without sound.
        Summary::Animation => gettext("GIF"),
        Summary::Document { name } => with_detail(gettext("File"), name),
        Summary::Audio { title } => with_detail(gettext("Audio"), title),
        Summary::Location => gettext("Location"),
        Summary::Contact { name } => with_detail(gettext("Contact"), name),
        Summary::Poll { question } => with_detail(gettext("Poll"), question),
        Summary::Dice { emoji } => emoji.clone(),
        Summary::Game { title } => with_detail(gettext("Game"), title),
        Summary::Invoice => gettext("Invoice"),
        Summary::Call { kind, .. } => call_text(*kind, is_outgoing),
        Summary::Service(kind) => short_service_text(kind),
        Summary::Unsupported => gettext("Unsupported message"),
    }
}

/// Adds the caption or name to the word for the content, if there is one.
fn with_detail(kind: String, detail: &str) -> String {
    if detail.is_empty() {
        return kind;
    }
    // Translators: {kind} is a content type, such as "Photo". {detail} is its caption or name.
    gettext("{kind}, {detail}")
        .replace("{kind}", &kind)
        .replace("{detail}", detail)
}

fn with_emoji(emoji: &str, kind: String) -> String {
    if emoji.is_empty() {
        kind
    } else {
        format!("{emoji} {kind}")
    }
}

fn call_text(kind: CallKind, is_outgoing: bool) -> String {
    match kind {
        CallKind::Voice => gettext("Voice call"),
        CallKind::Video => gettext("Video call"),
        CallKind::MissedVoice | CallKind::MissedVideo if is_outgoing => gettext("Cancelled call"),
        CallKind::MissedVoice => gettext("Missed call"),
        CallKind::MissedVideo => gettext("Missed video call"),
    }
}

/// Returns the words of an event for the chat list. The history shows a sentence.
fn short_service_text(kind: &ServiceKind) -> String {
    use ServiceKind as Kind;

    match kind {
        Kind::Chat(event) => short_chat_text(event),
        Kind::Member(event) => short_member_text(event),
        Kind::Topic(_) => gettext("Topic changed"),
        Kind::Call(_) => gettext("Video chat"),
        Kind::Gift(event) => short_gift_text(event),
        Kind::Payment(event) => short_payment_text(event),
        Kind::Post(_) => gettext("Suggested post"),
        Kind::Bot(event) => short_bot_text(event),
        Kind::Expired(_) => gettext("Expired media"),
        Kind::ProfilePhotoSuggested | Kind::BirthdateSuggested => gettext("Profile suggestion"),
        Kind::ChecklistTasksChanged | Kind::ChecklistTasksAdded { .. } => {
            gettext("Checklist updated")
        }
        Kind::ProximityAlert { .. } => gettext("Proximity alert"),
        Kind::Custom { text } => text.clone(),
    }
}

fn short_chat_text(event: &ChatEvent) -> String {
    match event {
        ChatEvent::GroupCreated { .. } => gettext("Group created"),
        ChatEvent::TitleChanged { .. } => gettext("Name changed"),
        ChatEvent::PhotoChanged => gettext("Picture changed"),
        ChatEvent::PhotoRemoved => gettext("Picture removed"),
        ChatEvent::UpgradedToSupergroup | ChatEvent::UpgradedFromGroup { .. } => {
            gettext("Group upgraded")
        }
        ChatEvent::MessagePinned => gettext("Message pinned"),
        ChatEvent::ScreenshotTaken => gettext("Screenshot taken"),
        ChatEvent::BackgroundChanged => gettext("Background changed"),
        ChatEvent::ThemeChanged | ChatEvent::ThemeReset => gettext("Theme changed"),
        ChatEvent::AutoDeleteChanged { .. } => gettext("Auto-delete timer changed"),
        ChatEvent::ChatBoosted => gettext("Chat boosted"),
    }
}

fn short_member_text(event: &MemberEvent) -> String {
    match event {
        MemberEvent::MembersAdded { .. } => gettext("Members added"),
        MemberEvent::MemberRemoved { .. } => gettext("Member removed"),
        MemberEvent::JoinedByLink | MemberEvent::JoinedByRequest => gettext("New member joined"),
        MemberEvent::OwnerLeft { .. } | MemberEvent::OwnerChanged { .. } => {
            gettext("Owner changed")
        }
        MemberEvent::ContactJoined => gettext("Joined Telegram"),
    }
}

fn short_gift_text(event: &GiftEvent) -> String {
    match event {
        GiftEvent::PremiumGifted
        | GiftEvent::StarsGifted { .. }
        | GiftEvent::ToncoinGifted
        | GiftEvent::GiftSent
        | GiftEvent::UniqueGiftSent
        | GiftEvent::GiftRefunded
        | GiftEvent::GiftOffer
        | GiftEvent::GiftOfferRejected => gettext("Gift"),
        GiftEvent::PremiumGiftCode
        | GiftEvent::GiveawayStarted
        | GiftEvent::Giveaway
        | GiftEvent::GiveawayEnded { .. }
        | GiftEvent::GiveawayStarPrize { .. } => gettext("Giveaway"),
    }
}

fn short_payment_text(event: &PaymentEvent) -> String {
    match event {
        PaymentEvent::PaymentSent
        | PaymentEvent::PaymentRefunded
        | PaymentEvent::PaidMessagesRefunded { .. } => gettext("Payment"),
        PaymentEvent::MessagePriceChanged { .. } | PaymentEvent::DirectMessagesDisabled => {
            gettext("Message price changed")
        }
    }
}

fn short_bot_text(event: &BotEvent) -> String {
    match event {
        BotEvent::GameScored { .. } => gettext("Game"),
        BotEvent::UsersShared { .. } | BotEvent::ChatShared => gettext("Chat shared"),
        BotEvent::BotAllowed | BotEvent::WebAppDataSent { .. } | BotEvent::PassportDataSent => {
            gettext("Bot data")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_detail_follows_the_content_word() {
        let photo = |caption: &str| Summary::Photo {
            caption: caption.to_owned(),
        };
        assert_eq!(summary_text(&photo(""), false), "Photo");
        assert_eq!(summary_text(&photo("Sea"), false), "Photo, Sea");
    }

    #[test]
    fn a_missed_outgoing_call_is_cancelled() {
        let missed = Summary::Call {
            kind: CallKind::MissedVoice,
            duration: 0,
        };
        assert_eq!(summary_text(&missed, true), "Cancelled call");
        assert_eq!(summary_text(&missed, false), "Missed call");
    }
}
