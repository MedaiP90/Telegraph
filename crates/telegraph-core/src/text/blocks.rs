// SPDX-License-Identifier: GPL-3.0-or-later

//! The render model of a text: paragraphs, code blocks, and quotes.

use std::ops::Range;

use tdlib_rs::types::FormattedText;

use super::entities::{self, Effect, Entity};

/// A part of a text that a widget of its own shows.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Block {
    /// Text with styles and links.
    Paragraph(Vec<Span>),
    /// A block of code.
    Pre {
        /// Name of the programming language. Can be empty.
        language: String,
        /// The code.
        text: String,
    },
    /// A block quote. It contains paragraphs and code blocks only.
    Quote {
        /// The quote shows only its first lines until the user expands it.
        expandable: bool,
        /// Content of the quote.
        blocks: Vec<Block>,
    },
}

/// A part of a paragraph with one style.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Span {
    /// The text.
    pub text: String,
    /// How the text looks.
    pub style: Style,
    /// What happens when the user activates the text.
    pub link: Option<Link>,
}

/// The look of a span.
#[expect(clippy::struct_excessive_bools, reason = "independent style flags")]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Style {
    /// Bold text.
    pub bold: bool,
    /// Italic text.
    pub italic: bool,
    /// Underlined text.
    pub underline: bool,
    /// Crossed out text.
    pub strikethrough: bool,
    /// Text that stays hidden until the user asks for it.
    pub spoiler: bool,
    /// Inline code.
    pub code: bool,
}

impl Style {
    fn add(&mut self, other: Self) {
        self.bold |= other.bold;
        self.italic |= other.italic;
        self.underline |= other.underline;
        self.strikethrough |= other.strikethrough;
        self.spoiler |= other.spoiler;
        self.code |= other.code;
    }
}

/// The target of an active part of a text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Link {
    /// A web or other address.
    Url {
        /// The address.
        url: String,
        /// Ask the user first: the text does not show the address, or it is not a web address.
        needs_confirmation: bool,
    },
    /// A mention of a user without a username, by user identifier.
    User(i64),
    /// A username, without the `@`.
    Username(String),
    /// A hashtag, with the `#`.
    Hashtag(String),
    /// A cashtag, with the `$`.
    Cashtag(String),
    /// A bot command, with the `/`.
    BotCommand(String),
    /// An email address.
    Email(String),
    /// A phone number.
    Phone(String),
    /// A hidden spoiler. The user activates it to show the text.
    Spoiler,
}

/// The quote and the code block that cover a part of the text, as entity indexes.
#[derive(Clone, Copy, Eq, PartialEq)]
struct Container {
    quote: Option<usize>,
    pre: Option<usize>,
}

/// Converts the text and its entities. Entities can nest and overlap.
///
/// A quote in a quote and a style in a code block have no effect.
#[must_use]
pub fn to_blocks(formatted: &FormattedText) -> Vec<Block> {
    let text = formatted.text.as_str();
    let entities = entities::read(formatted);

    let boundaries = boundaries(&entities, text.len());
    let mut blocks = Vec::new();
    let mut open_quote: Option<(usize, Vec<Block>)> = None;
    for (container, range) in parts(&entities, &boundaries) {
        if open_quote.as_ref().map(|(index, _)| *index) != container.quote {
            close_quote(&mut blocks, &entities, open_quote.take());
            open_quote = container.quote.map(|index| (index, Vec::new()));
        }
        let target = match &mut open_quote {
            Some((_, quoted)) => quoted,
            None => &mut blocks,
        };
        target.extend(leaf(text, &entities, container.pre, &boundaries, range));
    }
    close_quote(&mut blocks, &entities, open_quote);
    blocks
}

/// Returns the sorted bytes where the set of covering entities can change.
fn boundaries(entities: &[Entity], length: usize) -> Vec<usize> {
    let mut boundaries: Vec<usize> = entities
        .iter()
        .flat_map(|entity| [entity.range.start, entity.range.end])
        .chain([0, length])
        .collect();
    boundaries.sort_unstable();
    boundaries.dedup();
    boundaries
}

/// Splits the text where the quote or the code block changes.
fn parts(entities: &[Entity], boundaries: &[usize]) -> Vec<(Container, Range<usize>)> {
    let mut parts: Vec<(Container, Range<usize>)> = Vec::new();
    for edge in boundaries.windows(2) {
        let range = edge[0]..edge[1];
        let container = container(entities, &range);
        match parts.last_mut() {
            Some((last, joined)) if *last == container => joined.end = range.end,
            _ => parts.push((container, range)),
        }
    }
    parts
}

/// Returns the text without styles. `hidden` replaces each spoiler, if it is given.
#[must_use]
pub fn plain_text(blocks: &[Block], hidden: Option<&str>) -> String {
    let lines: Vec<String> = blocks
        .iter()
        .map(|block| match block {
            Block::Paragraph(spans) => paragraph_text(spans, hidden),
            Block::Pre { text, .. } => text.clone(),
            Block::Quote { blocks, .. } => plain_text(blocks, hidden),
        })
        .collect();
    lines.join("\n")
}

fn paragraph_text(spans: &[Span], hidden: Option<&str>) -> String {
    let mut text = String::new();
    let mut in_spoiler = false;
    for span in spans {
        match hidden.filter(|_| span.style.spoiler) {
            // One replacement for all the spans of a spoiler.
            Some(replacement) if !in_spoiler => text.push_str(replacement),
            Some(_) => {}
            None => text.push_str(&span.text),
        }
        in_spoiler = span.style.spoiler;
    }
    text
}

fn covering<'a>(
    entities: &'a [Entity],
    range: &'a Range<usize>,
) -> impl Iterator<Item = (usize, &'a Effect)> {
    entities
        .iter()
        .enumerate()
        .filter(|(_, entity)| entity.range.start <= range.start && range.end <= entity.range.end)
        .map(|(index, entity)| (index, &entity.effect))
}

fn container(entities: &[Entity], range: &Range<usize>) -> Container {
    let find = |wanted: fn(&Effect) -> bool| {
        covering(entities, range)
            .find(|(_, effect)| wanted(effect))
            .map(|(index, _)| index)
    };
    Container {
        quote: find(|effect| matches!(effect, Effect::Quote { .. })),
        pre: find(|effect| matches!(effect, Effect::Pre { .. })),
    }
}

fn close_quote(blocks: &mut Vec<Block>, entities: &[Entity], quote: Option<(usize, Vec<Block>)>) {
    let Some((index, quoted)) = quote else {
        return;
    };
    if let Effect::Quote { expandable } = entities[index].effect
        && !quoted.is_empty()
    {
        blocks.push(Block::Quote {
            expandable,
            blocks: quoted,
        });
    }
}

/// Returns the code block or the paragraph of a part. `None` if it has no text to show.
fn leaf(
    text: &str,
    entities: &[Entity],
    pre: Option<usize>,
    boundaries: &[usize],
    range: Range<usize>,
) -> Option<Block> {
    // The line break between two blocks is not a line of a block.
    let part = &text[range.clone()];
    let start = range.start + usize::from(part.starts_with('\n'));
    let end = range.end - usize::from(part.ends_with('\n'));
    if start >= end {
        return None;
    }
    if let Some(Effect::Pre { language }) = pre.map(|index| &entities[index].effect) {
        return Some(Block::Pre {
            language: language.clone(),
            text: text[start..end].to_owned(),
        });
    }
    let mut edges = vec![start];
    edges.extend(
        boundaries
            .iter()
            .copied()
            .filter(|&edge| start < edge && edge < end),
    );
    edges.push(end);
    let spans = edges
        .windows(2)
        .map(|edge| span(text, entities, edge[0]..edge[1]))
        .collect();
    Some(Block::Paragraph(spans))
}

fn span(text: &str, entities: &[Entity], range: Range<usize>) -> Span {
    let mut style = Style::default();
    let mut link = None;
    for (_, effect) in covering(entities, &range) {
        match effect {
            Effect::Style(other) => style.add(*other),
            // A link cannot contain a link. The first one wins.
            Effect::Link(target) => {
                link.get_or_insert_with(|| target.clone());
            }
            Effect::Pre { .. } | Effect::Quote { .. } => {}
        }
    }
    Span {
        text: text[range].to_owned(),
        style,
        link,
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use tdlib_rs::enums::TextEntityType;
    use tdlib_rs::types::{
        TextEntity, TextEntityTypeMentionName, TextEntityTypePreCode, TextEntityTypeTextUrl,
    };

    use super::*;
    use crate::text::to_pango_markup;

    fn blocks(text: &str, entities: Vec<(i32, i32, TextEntityType)>) -> Vec<Block> {
        to_blocks(&FormattedText {
            text: text.to_owned(),
            entities: entities
                .into_iter()
                .map(|(offset, length, r#type)| TextEntity {
                    offset,
                    length,
                    r#type,
                })
                .collect(),
        })
    }

    fn span_of(text: &str, set: impl FnOnce(&mut Span)) -> Span {
        let mut span = Span {
            text: text.to_owned(),
            ..Span::default()
        };
        set(&mut span);
        span
    }

    fn plain(text: &str) -> Block {
        Block::Paragraph(vec![span_of(text, |_| {})])
    }

    fn text_url(url: &str) -> TextEntityType {
        TextEntityType::TextUrl(TextEntityTypeTextUrl {
            url: url.to_owned(),
        })
    }

    fn url(url: &str, needs_confirmation: bool) -> Link {
        Link::Url {
            url: url.to_owned(),
            needs_confirmation,
        }
    }

    fn link_of(text: &str, kind: TextEntityType) -> Option<Link> {
        let length = i32::try_from(text.encode_utf16().count()).unwrap();
        match blocks(text, vec![(0, length, kind)]).remove(0) {
            Block::Paragraph(mut spans) => spans.remove(0).link,
            other => panic!("not a paragraph: {other:?}"),
        }
    }

    #[test]
    fn nested_bold_italic_and_link_combine() {
        let entities = vec![
            (0, 6, TextEntityType::Bold),
            (2, 2, TextEntityType::Italic),
            (0, 4, text_url("https://a.b")),
        ];
        let link = Some(url("https://a.b", true));
        assert_eq!(
            blocks("abcdef", entities),
            vec![Block::Paragraph(vec![
                span_of("ab", |span| {
                    span.style.bold = true;
                    span.link.clone_from(&link);
                }),
                span_of("cd", |span| {
                    span.style.bold = true;
                    span.style.italic = true;
                    span.link.clone_from(&link);
                }),
                span_of("ef", |span| span.style.bold = true),
            ])]
        );
    }

    #[test]
    fn a_quote_contains_a_code_block() {
        let pre = TextEntityType::PreCode(TextEntityTypePreCode {
            language: "rust".to_owned(),
        });
        let entities = vec![(2, 6, TextEntityType::ExpandableBlockQuote), (4, 4, pre)];
        assert_eq!(
            blocks("a\nq\ncode\nz", entities),
            vec![
                plain("a"),
                Block::Quote {
                    expandable: true,
                    blocks: vec![
                        plain("q"),
                        Block::Pre {
                            language: "rust".to_owned(),
                            text: "code".to_owned(),
                        },
                    ],
                },
                plain("z"),
            ]
        );
    }

    #[test]
    fn offsets_are_utf16_units() {
        // "😀" has 2 UTF-16 units and 4 bytes. "é" has 1 unit and 2 bytes.
        let Block::Paragraph(spans) =
            blocks("😀é bold", vec![(4, 4, TextEntityType::Bold)]).remove(0)
        else {
            panic!("not a paragraph");
        };
        assert_eq!(spans[0].text, "😀é ");
        assert_eq!(spans[1].text, "bold");
        assert!(spans[1].style.bold);
    }

    #[test]
    fn invalid_ranges_have_no_effect() {
        let entities = vec![
            (-1, 2, TextEntityType::Bold),
            (0, -1, TextEntityType::Bold),
            (9, 2, TextEntityType::Bold),
        ];
        assert_eq!(blocks("ab", entities), vec![plain("ab")]);
    }

    #[test]
    fn every_link_entity_has_its_target() {
        let mention = TextEntityType::MentionName(TextEntityTypeMentionName { user_id: 7 });
        let cases = [
            (
                "telegram.org",
                TextEntityType::Url,
                url("https://telegram.org", false),
            ),
            ("tg://x", TextEntityType::Url, url("tg://x", true)),
            ("Ada", mention, Link::User(7)),
            (
                "@ada",
                TextEntityType::Mention,
                Link::Username("ada".to_owned()),
            ),
            (
                "#a",
                TextEntityType::Hashtag,
                Link::Hashtag("#a".to_owned()),
            ),
            (
                "$A",
                TextEntityType::Cashtag,
                Link::Cashtag("$A".to_owned()),
            ),
            (
                "/go",
                TextEntityType::BotCommand,
                Link::BotCommand("/go".to_owned()),
            ),
            (
                "a@b.c",
                TextEntityType::EmailAddress,
                Link::Email("a@b.c".to_owned()),
            ),
            (
                "+1 2",
                TextEntityType::PhoneNumber,
                Link::Phone("+1 2".to_owned()),
            ),
        ];
        for (text, kind, link) in cases {
            assert_eq!(link_of(text, kind), Some(link), "{text}");
        }
    }

    #[test]
    fn a_text_url_opens_without_a_question_only_if_the_text_shows_it() {
        assert_eq!(
            link_of("a.b", text_url("https://a.b")),
            Some(url("https://a.b", false))
        );
        assert_eq!(
            link_of("https://bank.com", text_url("https://evil.com")),
            Some(url("https://evil.com", true))
        );
        assert_eq!(
            link_of("file:///etc", text_url("file:///etc")),
            Some(url("file:///etc", true))
        );
    }

    #[test]
    fn plain_text_can_hide_spoilers() {
        let entities = vec![
            (2, 4, TextEntityType::Spoiler),
            (2, 2, TextEntityType::Bold),
        ];
        let blocks = blocks("a secret", entities);
        assert_eq!(plain_text(&blocks, Some("[?]")), "a [?]et");
        assert_eq!(plain_text(&blocks, None), "a secret");
    }

    fn any_kind() -> impl Strategy<Value = TextEntityType> {
        prop_oneof![
            Just(TextEntityType::Bold),
            Just(TextEntityType::Spoiler),
            Just(TextEntityType::Url),
            Just(TextEntityType::Mention),
            Just(TextEntityType::Pre),
            Just(TextEntityType::BlockQuote),
            Just(TextEntityType::ExpandableBlockQuote),
            ".{0,8}".prop_map(|url| text_url(&url)),
        ]
    }

    proptest! {
        #[test]
        fn conversion_never_panics_and_keeps_the_text(
            text in "(a|é|😀|\n|<|&| ){0,24}",
            entities in prop::collection::vec((-2..40i32, -2..40i32, any_kind()), 0..8),
        ) {
            let result = blocks(&text, entities);
            // Only line breaks between blocks can go away.
            let kept: String = plain_text(&result, None).replace('\n', "");
            prop_assert_eq!(kept, text.replace('\n', ""));
            let mut pending = result;
            while let Some(block) = pending.pop() {
                match block {
                    Block::Paragraph(spans) => {
                        let _ = to_pango_markup(&spans);
                    }
                    Block::Quote { blocks, .. } => pending.extend(blocks),
                    Block::Pre { .. } => {}
                }
            }
        }
    }
}
