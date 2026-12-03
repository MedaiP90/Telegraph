// SPDX-License-Identifier: GPL-3.0-or-later

//! The translated text of a message summary.

use gettextrs::gettext;
use telegraph_core::{CallKind, ServiceKind, Summary};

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
        Summary::Service(kind) => service_text(*kind),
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

fn service_text(kind: ServiceKind) -> String {
    match kind {
        ServiceKind::GroupCreated => gettext("Group created"),
        ServiceKind::TitleChanged => gettext("Name changed"),
        ServiceKind::PhotoChanged => gettext("Picture changed"),
        ServiceKind::PhotoRemoved => gettext("Picture removed"),
        ServiceKind::MembersAdded => gettext("Members added"),
        ServiceKind::MemberRemoved => gettext("Member removed"),
        ServiceKind::MemberJoined => gettext("New member joined"),
        ServiceKind::OwnerChanged => gettext("Owner changed"),
        ServiceKind::GroupUpgraded => gettext("Group upgraded"),
        ServiceKind::MessagePinned => gettext("Message pinned"),
        ServiceKind::ScreenshotTaken => gettext("Screenshot taken"),
        ServiceKind::BackgroundChanged => gettext("Background changed"),
        ServiceKind::ThemeChanged => gettext("Theme changed"),
        ServiceKind::AutoDeleteChanged => gettext("Auto-delete timer changed"),
        ServiceKind::ChatBoosted => gettext("Chat boosted"),
        ServiceKind::TopicChanged => gettext("Topic changed"),
        ServiceKind::VideoChat => gettext("Video chat"),
        ServiceKind::ContactJoined => gettext("Joined Telegram"),
        ServiceKind::ExpiredMedia => gettext("Expired media"),
        ServiceKind::Gift => gettext("Gift"),
        ServiceKind::Giveaway => gettext("Giveaway"),
        ServiceKind::Payment => gettext("Payment"),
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
