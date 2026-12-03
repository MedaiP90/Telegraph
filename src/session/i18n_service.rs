// SPDX-License-Identifier: GPL-3.0-or-later

//! The translated sentence of a service message.

use gettextrs::{gettext, ngettext};
use telegraph_core::{
    BotEvent, CallEvent, ChatEvent, ExpiredMedia, GiftEvent, MemberEvent, MessageSender,
    PaymentEvent, PostEvent, ServiceKind, TopicEvent,
};

use crate::duration::{TimeUnit, in_largest_unit};

/// Who did the event of a service message.
pub struct Actor<'a> {
    pub sender: MessageSender,
    /// The account did the event. The sentence says "You".
    pub is_own: bool,
    /// Returns the name of a user or chat.
    pub name_of: &'a dyn Fn(MessageSender) -> String,
}

impl Actor<'_> {
    /// Chooses the sentence of the account or of another sender, and fills it.
    fn did(&self, own: &str, other: &str, values: &[(&str, &str)]) -> String {
        if self.is_own {
            return fill(own, values);
        }
        let name = (self.name_of)(self.sender);
        let mut values = values.to_vec();
        values.push(("{actor}", &name));
        fill(other, &values)
    }

    fn user_name(&self, user_id: i64) -> String {
        (self.name_of)(MessageSender::User(user_id))
    }

    fn user_names(&self, user_ids: &[i64]) -> String {
        let names: Vec<String> = user_ids.iter().map(|&id| self.user_name(id)).collect();
        names.join(", ")
    }

    /// Tells if the event is about the sender only.
    fn is_sender(&self, user_ids: &[i64]) -> bool {
        matches!((user_ids, self.sender), ([id], MessageSender::User(sender)) if *id == sender)
    }
}

/// Returns the sentence that tells about the event.
pub fn service_text(kind: &ServiceKind, actor: &Actor<'_>) -> String {
    use ServiceKind as Kind;

    match kind {
        Kind::Chat(event) => chat_text(event, actor),
        Kind::Member(event) => member_text(event, actor),
        Kind::Topic(event) => topic_text(event, actor),
        Kind::Call(event) => call_text(event, actor),
        Kind::ProfilePhotoSuggested => actor.did(
            &gettext("You suggested a profile picture"),
            &gettext("{actor} suggested a profile picture"),
            &[],
        ),
        Kind::BirthdateSuggested => actor.did(
            &gettext("You suggested a date of birth"),
            &gettext("{actor} suggested a date of birth"),
            &[],
        ),
        Kind::Custom { text } => text.clone(),
        Kind::Bot(event) => bot_text(event, actor),
        Kind::Payment(event) => payment_text(event, actor),
        Kind::Gift(event) => gift_text(event, actor),
        Kind::ChecklistTasksChanged => actor.did(
            &gettext("You updated the checklist"),
            &gettext("{actor} updated the checklist"),
            &[],
        ),
        Kind::ChecklistTasksAdded { count: tasks } => {
            let plural = length_count(*tasks);
            actor.did(
                &ngettext(
                    "You added {n} task to the checklist",
                    "You added {n} tasks to the checklist",
                    plural,
                ),
                &ngettext(
                    "{actor} added {n} task to the checklist",
                    "{actor} added {n} tasks to the checklist",
                    plural,
                ),
                &[("{n}", &tasks.to_string())],
            )
        }
        Kind::Post(event) => post_text(event),
        Kind::ProximityAlert {
            traveler,
            watcher,
            meters,
        } => fill(
            &ngettext(
                "{name} is now within {n} meter of {name2}",
                "{name} is now within {n} meters of {name2}",
                count(i64::from(*meters)),
            ),
            &[
                ("{name}", &(actor.name_of)(*traveler)),
                ("{name2}", &(actor.name_of)(*watcher)),
                ("{n}", &meters.to_string()),
            ],
        ),
        Kind::Expired(event) => expired_text(event),
    }
}

fn chat_text(event: &ChatEvent, actor: &Actor<'_>) -> String {
    match event {
        ChatEvent::GroupCreated { title } => actor.did(
            &gettext("You created “{title}”"),
            &gettext("{actor} created “{title}”"),
            &[("{title}", title)],
        ),
        ChatEvent::TitleChanged { title } => actor.did(
            &gettext("You changed the name to “{title}”"),
            &gettext("{actor} changed the name to “{title}”"),
            &[("{title}", title)],
        ),
        ChatEvent::PhotoChanged => actor.did(
            &gettext("You changed the picture"),
            &gettext("{actor} changed the picture"),
            &[],
        ),
        ChatEvent::PhotoRemoved => actor.did(
            &gettext("You removed the picture"),
            &gettext("{actor} removed the picture"),
            &[],
        ),
        ChatEvent::UpgradedToSupergroup => gettext("This group is now a supergroup"),
        ChatEvent::UpgradedFromGroup { title } => fill(
            &gettext("This supergroup was the group “{title}”"),
            &[("{title}", title)],
        ),
        ChatEvent::MessagePinned => actor.did(
            &gettext("You pinned a message"),
            &gettext("{actor} pinned a message"),
            &[],
        ),
        ChatEvent::ScreenshotTaken => actor.did(
            &gettext("You took a screenshot"),
            &gettext("{actor} took a screenshot"),
            &[],
        ),
        ChatEvent::BackgroundChanged => actor.did(
            &gettext("You changed the background"),
            &gettext("{actor} changed the background"),
            &[],
        ),
        ChatEvent::ThemeChanged => actor.did(
            &gettext("You changed the theme"),
            &gettext("{actor} changed the theme"),
            &[],
        ),
        ChatEvent::ThemeReset => actor.did(
            &gettext("You reset the theme"),
            &gettext("{actor} reset the theme"),
            &[],
        ),
        ChatEvent::AutoDeleteChanged { seconds: 0 } => actor.did(
            &gettext("You turned off auto-delete"),
            &gettext("{actor} turned off auto-delete"),
            &[],
        ),
        ChatEvent::AutoDeleteChanged { seconds } => actor.did(
            // Translators: {duration} is a time span, such as "7 days".
            &gettext("You set the auto-delete timer to {duration}"),
            &gettext("{actor} set the auto-delete timer to {duration}"),
            &[("{duration}", &duration_text(*seconds))],
        ),
        ChatEvent::ChatBoosted => actor.did(
            &gettext("You boosted the chat"),
            &gettext("{actor} boosted the chat"),
            &[],
        ),
    }
}

fn left_text(actor: &Actor<'_>) -> String {
    actor.did(&gettext("You left"), &gettext("{actor} left"), &[])
}

fn member_text(event: &MemberEvent, actor: &Actor<'_>) -> String {
    match event {
        MemberEvent::MembersAdded { user_ids } if actor.is_sender(user_ids) => {
            actor.did(&gettext("You joined"), &gettext("{actor} joined"), &[])
        }
        MemberEvent::MembersAdded { user_ids } => actor.did(
            &gettext("You added {members}"),
            &gettext("{actor} added {members}"),
            &[("{members}", &actor.user_names(user_ids))],
        ),
        MemberEvent::JoinedByLink => actor.did(
            &gettext("You joined with an invite link"),
            &gettext("{actor} joined with an invite link"),
            &[],
        ),
        MemberEvent::JoinedByRequest => actor.did(
            &gettext("Your request to join was approved"),
            &gettext("{actor} joined after a request"),
            &[],
        ),
        MemberEvent::MemberRemoved { user_id } if actor.is_sender(&[*user_id]) => left_text(actor),
        MemberEvent::MemberRemoved { user_id } => actor.did(
            &gettext("You removed {member}"),
            &gettext("{actor} removed {member}"),
            &[("{member}", &actor.user_name(*user_id))],
        ),
        MemberEvent::OwnerLeft { new_owner_id: 0 } => left_text(actor),
        MemberEvent::OwnerLeft { new_owner_id } => actor.did(
            &gettext("You left. {member} is the new owner"),
            &gettext("{actor} left. {member} is the new owner"),
            &[("{member}", &actor.user_name(*new_owner_id))],
        ),
        MemberEvent::OwnerChanged { new_owner_id } => actor.did(
            &gettext("You made {member} the new owner"),
            &gettext("{actor} made {member} the new owner"),
            &[("{member}", &actor.user_name(*new_owner_id))],
        ),
        MemberEvent::ContactJoined => actor.did(
            &gettext("You joined Telegram"),
            &gettext("{actor} joined Telegram"),
            &[],
        ),
    }
}

fn topic_text(event: &TopicEvent, actor: &Actor<'_>) -> String {
    match event {
        TopicEvent::TopicCreated { name } => actor.did(
            &gettext("You created the topic “{title}”"),
            &gettext("{actor} created the topic “{title}”"),
            &[("{title}", name)],
        ),
        TopicEvent::TopicRenamed { name } => actor.did(
            &gettext("You renamed the topic to “{title}”"),
            &gettext("{actor} renamed the topic to “{title}”"),
            &[("{title}", name)],
        ),
        TopicEvent::TopicIconChanged => actor.did(
            &gettext("You changed the topic icon"),
            &gettext("{actor} changed the topic icon"),
            &[],
        ),
        TopicEvent::TopicClosed => actor.did(
            &gettext("You closed the topic"),
            &gettext("{actor} closed the topic"),
            &[],
        ),
        TopicEvent::TopicReopened => actor.did(
            &gettext("You reopened the topic"),
            &gettext("{actor} reopened the topic"),
            &[],
        ),
        TopicEvent::TopicHidden => actor.did(
            &gettext("You hid the topic"),
            &gettext("{actor} hid the topic"),
            &[],
        ),
        TopicEvent::TopicShown => actor.did(
            &gettext("You showed the topic again"),
            &gettext("{actor} showed the topic again"),
            &[],
        ),
    }
}

fn call_text(event: &CallEvent, actor: &Actor<'_>) -> String {
    match event {
        CallEvent::VideoChatScheduled => actor.did(
            &gettext("You scheduled a video chat"),
            &gettext("{actor} scheduled a video chat"),
            &[],
        ),
        CallEvent::VideoChatStarted => actor.did(
            &gettext("You started a video chat"),
            &gettext("{actor} started a video chat"),
            &[],
        ),
        CallEvent::VideoChatEnded => actor.did(
            &gettext("You ended the video chat"),
            &gettext("{actor} ended the video chat"),
            &[],
        ),
        CallEvent::VideoChatInvitation { user_ids } => actor.did(
            &gettext("You invited {members} to the video chat"),
            &gettext("{actor} invited {members} to the video chat"),
            &[("{members}", &actor.user_names(user_ids))],
        ),
        CallEvent::GroupCall { was_missed: false } => gettext("Group call"),
        CallEvent::GroupCall { was_missed: true } => gettext("Missed group call"),
    }
}

fn gift_text(event: &GiftEvent, actor: &Actor<'_>) -> String {
    match event {
        GiftEvent::PremiumGifted => actor.did(
            &gettext("You gave Telegram Premium as a gift"),
            &gettext("{actor} gave Telegram Premium as a gift"),
            &[],
        ),
        GiftEvent::PremiumGiftCode => gettext("Telegram Premium gift code"),
        GiftEvent::GiveawayStarted => actor.did(
            &gettext("You started a giveaway"),
            &gettext("{actor} started a giveaway"),
            &[],
        ),
        GiftEvent::Giveaway => gettext("Giveaway"),
        GiftEvent::GiveawayEnded { winner_count } => counted(
            &ngettext(
                "A giveaway ended with {n} winner",
                "A giveaway ended with {n} winners",
                count(i64::from(*winner_count)),
            ),
            i64::from(*winner_count),
        ),
        GiftEvent::GiveawayStarPrize { star_count } => counted(
            &ngettext(
                "Giveaway prize: {n} star",
                "Giveaway prize: {n} stars",
                count(*star_count),
            ),
            *star_count,
        ),
        GiftEvent::StarsGifted { star_count } => actor.did(
            &ngettext(
                "You sent a gift of {n} star",
                "You sent a gift of {n} stars",
                count(*star_count),
            ),
            &ngettext(
                "{actor} sent a gift of {n} star",
                "{actor} sent a gift of {n} stars",
                count(*star_count),
            ),
            &[("{n}", &star_count.to_string())],
        ),
        GiftEvent::ToncoinGifted => actor.did(
            &gettext("You sent a gift of Toncoin"),
            &gettext("{actor} sent a gift of Toncoin"),
            &[],
        ),
        GiftEvent::GiftSent => actor.did(
            &gettext("You sent a gift"),
            &gettext("{actor} sent a gift"),
            &[],
        ),
        GiftEvent::UniqueGiftSent => actor.did(
            &gettext("You sent a unique gift"),
            &gettext("{actor} sent a unique gift"),
            &[],
        ),
        GiftEvent::GiftRefunded => gettext("A gift was refunded"),
        GiftEvent::GiftOffer => actor.did(
            &gettext("You made an offer for a gift"),
            &gettext("{actor} made an offer for a gift"),
            &[],
        ),
        GiftEvent::GiftOfferRejected => gettext("An offer for a gift was not accepted"),
    }
}

fn payment_text(event: &PaymentEvent, actor: &Actor<'_>) -> String {
    match event {
        PaymentEvent::PaymentSent => actor.did(
            &gettext("You made a payment"),
            &gettext("{actor} made a payment"),
            &[],
        ),
        PaymentEvent::PaymentRefunded => gettext("A payment was refunded"),
        PaymentEvent::PaidMessagesRefunded { star_count } => counted(
            &ngettext(
                "{n} star was refunded for paid messages",
                "{n} stars were refunded for paid messages",
                count(*star_count),
            ),
            *star_count,
        ),
        PaymentEvent::MessagePriceChanged { star_count: 0 } => gettext("Messages are now free"),
        PaymentEvent::MessagePriceChanged { star_count } => counted(
            &ngettext(
                "A message now costs {n} star",
                "A message now costs {n} stars",
                count(*star_count),
            ),
            *star_count,
        ),
        PaymentEvent::DirectMessagesDisabled => gettext("Direct messages are now off"),
    }
}

fn post_text(event: &PostEvent) -> String {
    match event {
        PostEvent::SuggestedPostApprovalFailed => gettext("A suggested post could not be approved"),
        PostEvent::SuggestedPostApproved => gettext("A suggested post was approved"),
        PostEvent::SuggestedPostDeclined => gettext("A suggested post was declined"),
        PostEvent::SuggestedPostPaid => gettext("A suggested post was paid"),
        PostEvent::SuggestedPostRefunded => gettext("The payment of a suggested post was refunded"),
    }
}

fn bot_text(event: &BotEvent, actor: &Actor<'_>) -> String {
    match event {
        BotEvent::GameScored { score } => {
            let points = count(i64::from(*score));
            actor.did(
                &ngettext("You scored {n} point", "You scored {n} points", points),
                &ngettext(
                    "{actor} scored {n} point",
                    "{actor} scored {n} points",
                    points,
                ),
                &[("{n}", &score.to_string())],
            )
        }
        BotEvent::UsersShared { count: users } => {
            let plural = length_count(*users);
            actor.did(
                &ngettext("You shared {n} user", "You shared {n} users", plural),
                &ngettext(
                    "{actor} shared {n} user",
                    "{actor} shared {n} users",
                    plural,
                ),
                &[("{n}", &users.to_string())],
            )
        }
        BotEvent::ChatShared => actor.did(
            &gettext("You shared a chat"),
            &gettext("{actor} shared a chat"),
            &[],
        ),
        BotEvent::BotAllowed => gettext("The bot can now send you messages"),
        BotEvent::WebAppDataSent { button_text } => fill(
            // Translators: {button} is the text of a button of a bot.
            &gettext("Data from “{button}” was sent to the bot"),
            &[("{button}", button_text)],
        ),
        BotEvent::PassportDataSent => gettext("Telegram Passport data was sent"),
    }
}

fn expired_text(event: &ExpiredMedia) -> String {
    match event {
        ExpiredMedia::PhotoExpired => gettext("The photo expired"),
        ExpiredMedia::VideoExpired => gettext("The video expired"),
        ExpiredMedia::VideoNoteExpired => gettext("The video message expired"),
        ExpiredMedia::VoiceNoteExpired => gettext("The voice message expired"),
    }
}

/// Replaces each placeholder one time. A value that looks like a placeholder stays:
/// names and titles come from other users.
fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut text = String::new();
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        text.push_str(&rest[..start]);
        rest = &rest[start..];
        let found = values.iter().find(|(key, _)| rest.starts_with(key));
        let (value, length) = found.map_or(("{", 1), |(key, value)| (value, key.len()));
        text.push_str(value);
        rest = &rest[length..];
    }
    text.push_str(rest);
    text
}

fn counted(template: &str, number: i64) -> String {
    fill(template, &[("{n}", &number.to_string())])
}

/// Converts a number to the type that chooses the plural form.
fn count(number: i64) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

/// Converts a number of items to the type that chooses the plural form.
fn length_count(length: usize) -> u32 {
    u32::try_from(length).unwrap_or(u32::MAX)
}

fn duration_text(seconds: u32) -> String {
    let (unit, number) = in_largest_unit(seconds, TimeUnit::Second, TimeUnit::Day);
    let template = match unit {
        TimeUnit::Second => ngettext("{n} second", "{n} seconds", number),
        TimeUnit::Minute => ngettext("{n} minute", "{n} minutes", number),
        TimeUnit::Hour => ngettext("{n} hour", "{n} hours", number),
        TimeUnit::Day => ngettext("{n} day", "{n} days", number),
    };
    counted(&template, i64::from(number))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name_of(sender: MessageSender) -> String {
        match sender {
            MessageSender::User(1) => "Ada".to_owned(),
            MessageSender::User(_) => "Bob".to_owned(),
            MessageSender::Chat(_) => "News".to_owned(),
        }
    }

    fn text(kind: &ServiceKind, is_own: bool) -> String {
        let actor = Actor {
            sender: MessageSender::User(1),
            is_own,
            name_of: &name_of,
        };
        service_text(kind, &actor)
    }

    fn every_kind() -> Vec<ServiceKind> {
        use ServiceKind as Kind;
        let title = || "News".to_owned();
        vec![
            Kind::Chat(ChatEvent::GroupCreated { title: title() }),
            Kind::Chat(ChatEvent::TitleChanged { title: title() }),
            Kind::Chat(ChatEvent::PhotoChanged),
            Kind::Chat(ChatEvent::PhotoRemoved),
            Kind::Member(MemberEvent::MembersAdded { user_ids: vec![1] }),
            Kind::Member(MemberEvent::MembersAdded { user_ids: vec![2] }),
            Kind::Member(MemberEvent::JoinedByLink),
            Kind::Member(MemberEvent::JoinedByRequest),
            Kind::Member(MemberEvent::MemberRemoved { user_id: 1 }),
            Kind::Member(MemberEvent::MemberRemoved { user_id: 2 }),
            Kind::Member(MemberEvent::OwnerLeft { new_owner_id: 0 }),
            Kind::Member(MemberEvent::OwnerLeft { new_owner_id: 2 }),
            Kind::Member(MemberEvent::OwnerChanged { new_owner_id: 2 }),
            Kind::Chat(ChatEvent::UpgradedToSupergroup),
            Kind::Chat(ChatEvent::UpgradedFromGroup { title: title() }),
            Kind::Chat(ChatEvent::MessagePinned),
            Kind::Chat(ChatEvent::ScreenshotTaken),
            Kind::Chat(ChatEvent::BackgroundChanged),
            Kind::Chat(ChatEvent::ThemeChanged),
            Kind::Chat(ChatEvent::ThemeReset),
            Kind::Chat(ChatEvent::AutoDeleteChanged { seconds: 0 }),
            Kind::Chat(ChatEvent::AutoDeleteChanged { seconds: 86_400 }),
            Kind::Chat(ChatEvent::ChatBoosted),
            Kind::Topic(TopicEvent::TopicCreated { name: title() }),
            Kind::Topic(TopicEvent::TopicRenamed { name: title() }),
            Kind::Topic(TopicEvent::TopicIconChanged),
            Kind::Topic(TopicEvent::TopicClosed),
            Kind::Topic(TopicEvent::TopicReopened),
            Kind::Topic(TopicEvent::TopicHidden),
            Kind::Topic(TopicEvent::TopicShown),
            Kind::Call(CallEvent::VideoChatScheduled),
            Kind::Call(CallEvent::VideoChatStarted),
            Kind::Call(CallEvent::VideoChatEnded),
            Kind::Call(CallEvent::VideoChatInvitation { user_ids: vec![2] }),
            Kind::Call(CallEvent::GroupCall { was_missed: false }),
            Kind::Call(CallEvent::GroupCall { was_missed: true }),
            Kind::ProfilePhotoSuggested,
            Kind::BirthdateSuggested,
            Kind::Custom { text: title() },
            Kind::Bot(BotEvent::GameScored { score: 3 }),
            Kind::Payment(PaymentEvent::PaymentSent),
            Kind::Payment(PaymentEvent::PaymentRefunded),
            Kind::Gift(GiftEvent::PremiumGifted),
            Kind::Gift(GiftEvent::PremiumGiftCode),
            Kind::Gift(GiftEvent::GiveawayStarted),
            Kind::Gift(GiftEvent::Giveaway),
            Kind::Gift(GiftEvent::GiveawayEnded { winner_count: 2 }),
            Kind::Gift(GiftEvent::GiveawayStarPrize { star_count: 2 }),
            Kind::Gift(GiftEvent::StarsGifted { star_count: 2 }),
            Kind::Gift(GiftEvent::ToncoinGifted),
            Kind::Gift(GiftEvent::GiftSent),
            Kind::Gift(GiftEvent::UniqueGiftSent),
            Kind::Gift(GiftEvent::GiftRefunded),
            Kind::Gift(GiftEvent::GiftOffer),
            Kind::Gift(GiftEvent::GiftOfferRejected),
            Kind::Payment(PaymentEvent::PaidMessagesRefunded { star_count: 2 }),
            Kind::Payment(PaymentEvent::MessagePriceChanged { star_count: 0 }),
            Kind::Payment(PaymentEvent::MessagePriceChanged { star_count: 2 }),
            Kind::Payment(PaymentEvent::DirectMessagesDisabled),
            Kind::ChecklistTasksChanged,
            Kind::ChecklistTasksAdded { count: 2 },
            Kind::Post(PostEvent::SuggestedPostApprovalFailed),
            Kind::Post(PostEvent::SuggestedPostApproved),
            Kind::Post(PostEvent::SuggestedPostDeclined),
            Kind::Post(PostEvent::SuggestedPostPaid),
            Kind::Post(PostEvent::SuggestedPostRefunded),
            Kind::Member(MemberEvent::ContactJoined),
            Kind::Bot(BotEvent::UsersShared { count: 2 }),
            Kind::Bot(BotEvent::ChatShared),
            Kind::Bot(BotEvent::BotAllowed),
            Kind::Bot(BotEvent::WebAppDataSent {
                button_text: title(),
            }),
            Kind::Bot(BotEvent::PassportDataSent),
            Kind::ProximityAlert {
                traveler: MessageSender::User(1),
                watcher: MessageSender::User(2),
                meters: 100,
            },
            Kind::Expired(ExpiredMedia::PhotoExpired),
            Kind::Expired(ExpiredMedia::VideoExpired),
            Kind::Expired(ExpiredMedia::VideoNoteExpired),
            Kind::Expired(ExpiredMedia::VoiceNoteExpired),
        ]
    }

    #[test]
    fn every_kind_has_a_text_without_placeholders() {
        for kind in every_kind() {
            for is_own in [false, true] {
                let text = text(&kind, is_own);
                assert!(!text.is_empty() && !text.contains('{'), "{kind:?}: {text}");
            }
        }
    }

    #[test]
    fn the_account_is_you() {
        let kind = ServiceKind::Chat(ChatEvent::MessagePinned);
        assert_eq!(text(&kind, false), "Ada pinned a message");
        assert_eq!(text(&kind, true), "You pinned a message");
    }

    #[test]
    fn a_member_who_adds_only_themselves_joins() {
        let added = |id| ServiceKind::Member(MemberEvent::MembersAdded { user_ids: vec![id] });
        assert_eq!(text(&added(1), false), "Ada joined");
        assert_eq!(text(&added(2), false), "Ada added Bob");
    }

    #[test]
    fn a_value_with_a_placeholder_stays_as_it_is() {
        let kind = ServiceKind::Chat(ChatEvent::TitleChanged {
            title: "{actor}".to_owned(),
        });
        assert_eq!(text(&kind, false), "Ada changed the name to “{actor}”");
    }
}
