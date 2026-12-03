// SPDX-License-Identifier: GPL-3.0-or-later

//! Reads the entities of a `TDLib` text as byte ranges with an effect.

use std::ops::Range;

use tdlib_rs::enums::TextEntityType;
use tdlib_rs::types::{FormattedText, TextEntity};

use super::blocks::{Link, Style};

/// What an entity does to its part of the text.
#[derive(Debug)]
pub(super) enum Effect {
    Style(Style),
    Link(Link),
    Pre { language: String },
    Quote { expandable: bool },
}

/// An effect and the bytes of the text that it covers. The range is not empty and its ends
/// are character boundaries.
#[derive(Debug)]
pub(super) struct Entity {
    pub(super) range: Range<usize>,
    pub(super) effect: Effect,
}

/// Returns the entities that have an effect, in the order of the text.
pub(super) fn read(formatted: &FormattedText) -> Vec<Entity> {
    formatted
        .entities
        .iter()
        .filter_map(|entity| convert(&formatted.text, entity))
        .collect()
}

fn convert(text: &str, entity: &TextEntity) -> Option<Entity> {
    let offset = usize::try_from(entity.offset).ok()?;
    let length = usize::try_from(entity.length).ok()?;
    let range = byte_index(text, offset)..byte_index(text, offset.saturating_add(length));
    if range.is_empty() {
        return None;
    }
    let effect = effect(&entity.r#type, &text[range.clone()])?;
    Some(Entity { range, effect })
}

/// Returns `None` for an entity that shows as plain text. `shown` is the text it covers.
fn effect(kind: &TextEntityType, shown: &str) -> Option<Effect> {
    block_effect(kind)
        .or_else(|| style(kind).map(Effect::Style))
        .or_else(|| link(kind, shown).map(Effect::Link))
}

fn block_effect(kind: &TextEntityType) -> Option<Effect> {
    Some(match kind {
        TextEntityType::Pre => Effect::Pre {
            language: String::new(),
        },
        TextEntityType::PreCode(code) => Effect::Pre {
            language: code.language.clone(),
        },
        TextEntityType::BlockQuote => Effect::Quote { expandable: false },
        TextEntityType::ExpandableBlockQuote => Effect::Quote { expandable: true },
        _ => return None,
    })
}

fn style(kind: &TextEntityType) -> Option<Style> {
    let mut style = Style::default();
    let flag = match kind {
        TextEntityType::Bold => &mut style.bold,
        TextEntityType::Italic => &mut style.italic,
        TextEntityType::Underline => &mut style.underline,
        TextEntityType::Strikethrough => &mut style.strikethrough,
        TextEntityType::Spoiler => &mut style.spoiler,
        TextEntityType::Code => &mut style.code,
        _ => return None,
    };
    *flag = true;
    Some(style)
}

fn link(kind: &TextEntityType, shown: &str) -> Option<Link> {
    let owned = || shown.to_owned();
    Some(match kind {
        TextEntityType::Url => url_link(absolute_url(shown), shown),
        TextEntityType::TextUrl(text_url) => url_link(text_url.url.clone(), shown),
        TextEntityType::MentionName(mention) => Link::User(mention.user_id),
        TextEntityType::Mention => Link::Username(shown.trim_start_matches('@').to_owned()),
        TextEntityType::Hashtag => Link::Hashtag(owned()),
        TextEntityType::Cashtag => Link::Cashtag(owned()),
        TextEntityType::BotCommand => Link::BotCommand(owned()),
        TextEntityType::EmailAddress => Link::Email(owned()),
        TextEntityType::PhoneNumber => Link::Phone(owned()),
        _ => return None,
    })
}

/// A link opens without a question only if it is a web address and the user sees it.
fn url_link(url: String, shown: &str) -> Link {
    let is_web = url.starts_with("https://") || url.starts_with("http://");
    let is_shown = url == shown || url == absolute_url(shown);
    Link::Url {
        needs_confirmation: !(is_web && is_shown),
        url,
    }
}

/// `TDLib` counts in UTF-16 code units. Returns the byte index of the first character that
/// starts at or after `utf16_offset`, or the length of the text.
fn byte_index(text: &str, utf16_offset: usize) -> usize {
    let mut units = 0;
    for (index, character) in text.char_indices() {
        if units >= utf16_offset {
            return index;
        }
        units += character.len_utf16();
    }
    text.len()
}

/// A URL in a text can have no scheme, for example `telegram.org`.
fn absolute_url(url: &str) -> String {
    if url.contains("://") {
        url.to_owned()
    } else {
        format!("https://{url}")
    }
}
