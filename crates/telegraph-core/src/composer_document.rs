// SPDX-License-Identifier: GPL-3.0-or-later

//! The formatted text that the user writes, and its conversion from and to `TDLib`.

use std::ops::Range;

use tdlib_rs::enums::TextEntityType;
use tdlib_rs::types::{FormattedText, TextEntity, TextEntityTypePreCode, TextEntityTypeTextUrl};

/// A format that the user can apply to a part of the text.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ComposerStyle {
    /// Bold text.
    Bold,
    /// Italic text.
    Italic,
    /// Underlined text.
    Underline,
    /// Struck through text.
    Strikethrough,
    /// Text that is hidden until the reader selects it.
    Spoiler,
    /// Monospace text in a line.
    Code,
    /// A block of code.
    Pre {
        /// Programming language. Empty if unknown.
        language: String,
    },
    /// A block quote.
    Quote {
        /// The reader sees the first lines and can show the rest.
        expandable: bool,
    },
    /// Text that opens an address.
    Link {
        /// The address.
        url: String,
    },
}

/// A format and the characters (Unicode scalar values) that it covers.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StyleRange {
    /// Character offsets in the text.
    pub range: Range<usize>,
    /// Format of the characters.
    pub style: ComposerStyle,
}

/// A text and its formats.
///
/// The ranges are inside the text and are not empty. Ranges of the same style do not
/// overlap and do not touch. They are in the order of the text.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ComposerDocument {
    text: String,
    ranges: Vec<StyleRange>,
}

impl ComposerDocument {
    /// Creates a document. Cuts the ranges at the end of the text and merges them.
    #[must_use]
    pub fn new(text: String, ranges: Vec<StyleRange>) -> Self {
        let length = text.chars().count();
        let ranges = normalize(ranges, length);
        Self { text, ranges }
    }

    /// The text without formats.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The formats of the text.
    #[must_use]
    pub fn ranges(&self) -> &[StyleRange] {
        &self.ranges
    }

    /// Returns the `TDLib` text. `TDLib` counts in UTF-16 code units.
    #[must_use]
    pub fn to_formatted_text(&self) -> FormattedText {
        let units = utf16_offsets(&self.text);
        let entities = self
            .ranges
            .iter()
            .map(|StyleRange { range, style }| TextEntity {
                offset: to_i32(units[range.start]),
                length: to_i32(units[range.end] - units[range.start]),
                r#type: entity_type(style),
            })
            .collect();
        FormattedText {
            text: self.text.clone(),
            entities,
        }
    }

    /// Reads a `TDLib` text. Drops the entities that the user cannot apply.
    #[must_use]
    pub fn from_formatted_text(formatted: &FormattedText) -> Self {
        let units = utf16_offsets(&formatted.text);
        let character_at = |unit: i32| {
            let unit = usize::try_from(unit).unwrap_or(0);
            units.partition_point(|&start| start < unit)
        };
        let ranges = formatted
            .entities
            .iter()
            .filter_map(|entity| {
                let end = entity.offset.saturating_add(entity.length);
                Some(StyleRange {
                    range: character_at(entity.offset)..character_at(end),
                    style: composer_style(&entity.r#type)?,
                })
            })
            .collect();
        Self::new(formatted.text.clone(), ranges)
    }

    /// Returns the value that Telegraph puts on the clipboard.
    ///
    /// # Panics
    ///
    /// Never: a formatted text has only strings and numbers.
    #[must_use]
    pub fn to_clipboard_json(&self) -> String {
        serde_json::to_string(&self.to_formatted_text())
            .expect("a formatted text has only strings and numbers")
    }

    /// Reads a clipboard value. Returns `None` if the value is not a formatted text.
    #[must_use]
    pub fn from_clipboard_json(json: &[u8]) -> Option<Self> {
        let formatted = serde_json::from_slice(json).ok()?;
        Some(Self::from_formatted_text(&formatted))
    }
}

/// The UTF-16 offset of each character, and of the end of the text.
fn utf16_offsets(text: &str) -> Vec<usize> {
    let mut end = 0;
    let after_each = text.chars().map(|character| {
        end += character.len_utf16();
        end
    });
    std::iter::once(0).chain(after_each).collect()
}

/// A message has a few thousand characters, so the offsets always fit.
fn to_i32(offset: usize) -> i32 {
    i32::try_from(offset).unwrap_or(i32::MAX)
}

fn normalize(mut ranges: Vec<StyleRange>, length: usize) -> Vec<StyleRange> {
    for item in &mut ranges {
        item.range.end = item.range.end.min(length);
    }
    ranges.retain(|item| item.range.start < item.range.end);
    ranges.sort_by(|a, b| (&a.style, a.range.start).cmp(&(&b.style, b.range.start)));
    ranges.dedup_by(|next, previous| {
        let is_joined = next.style == previous.style && next.range.start <= previous.range.end;
        if is_joined {
            previous.range.end = previous.range.end.max(next.range.end);
        }
        is_joined
    });
    ranges.sort_by(|a, b| {
        (a.range.start, a.range.end, &a.style).cmp(&(b.range.start, b.range.end, &b.style))
    });
    ranges
}

fn entity_type(style: &ComposerStyle) -> TextEntityType {
    match style {
        ComposerStyle::Bold => TextEntityType::Bold,
        ComposerStyle::Italic => TextEntityType::Italic,
        ComposerStyle::Underline => TextEntityType::Underline,
        ComposerStyle::Strikethrough => TextEntityType::Strikethrough,
        ComposerStyle::Spoiler => TextEntityType::Spoiler,
        ComposerStyle::Code => TextEntityType::Code,
        ComposerStyle::Pre { language } if language.is_empty() => TextEntityType::Pre,
        ComposerStyle::Pre { language } => TextEntityType::PreCode(TextEntityTypePreCode {
            language: language.clone(),
        }),
        ComposerStyle::Quote { expandable: false } => TextEntityType::BlockQuote,
        ComposerStyle::Quote { expandable: true } => TextEntityType::ExpandableBlockQuote,
        ComposerStyle::Link { url } => {
            TextEntityType::TextUrl(TextEntityTypeTextUrl { url: url.clone() })
        }
    }
}

/// `TDLib` finds addresses, hashtags, and similar entities again when it sends.
fn composer_style(kind: &TextEntityType) -> Option<ComposerStyle> {
    Some(match kind {
        TextEntityType::Bold => ComposerStyle::Bold,
        TextEntityType::Italic => ComposerStyle::Italic,
        TextEntityType::Underline => ComposerStyle::Underline,
        TextEntityType::Strikethrough => ComposerStyle::Strikethrough,
        TextEntityType::Spoiler => ComposerStyle::Spoiler,
        TextEntityType::Code => ComposerStyle::Code,
        TextEntityType::Pre => ComposerStyle::Pre {
            language: String::new(),
        },
        TextEntityType::PreCode(code) => ComposerStyle::Pre {
            language: code.language.clone(),
        },
        TextEntityType::BlockQuote => ComposerStyle::Quote { expandable: false },
        TextEntityType::ExpandableBlockQuote => ComposerStyle::Quote { expandable: true },
        TextEntityType::TextUrl(link) => ComposerStyle::Link {
            url: link.url.clone(),
        },
        // `MentionName` comes with task M4-10, custom emoji with milestone 6.
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn styled(range: Range<usize>, style: ComposerStyle) -> StyleRange {
        StyleRange { range, style }
    }

    fn offsets(formatted: &FormattedText) -> Vec<(i32, i32)> {
        formatted
            .entities
            .iter()
            .map(|entity| (entity.offset, entity.length))
            .collect()
    }

    #[test]
    fn offsets_count_utf16_units() {
        let document = ComposerDocument::new(
            "a😀b😀".to_owned(),
            vec![
                styled(1..2, ComposerStyle::Bold),
                styled(2..4, ComposerStyle::Italic),
            ],
        );
        assert_eq!(offsets(&document.to_formatted_text()), [(1, 2), (3, 3)]);
    }

    #[test]
    fn ranges_of_one_style_merge_and_other_styles_overlap() {
        let document = ComposerDocument::new(
            "abcdefgh".to_owned(),
            vec![
                styled(4..6, ComposerStyle::Bold),
                styled(0..2, ComposerStyle::Bold),
                styled(2..4, ComposerStyle::Bold),
                styled(1..99, ComposerStyle::Italic),
                styled(3..3, ComposerStyle::Spoiler),
            ],
        );
        assert_eq!(
            document.ranges(),
            [
                styled(0..6, ComposerStyle::Bold),
                styled(1..8, ComposerStyle::Italic)
            ]
        );
    }

    #[test]
    fn links_to_other_addresses_do_not_merge() {
        let link = |url: &str| ComposerStyle::Link {
            url: url.to_owned(),
        };
        let document = ComposerDocument::new(
            "ab".to_owned(),
            vec![styled(0..1, link("a.org")), styled(1..2, link("b.org"))],
        );
        assert_eq!(document.ranges().len(), 2);
    }

    #[test]
    fn bad_entities_are_dropped_or_cut() {
        let entity = |offset, length, r#type| TextEntity {
            offset,
            length,
            r#type,
        };
        let formatted = FormattedText {
            text: "abc".to_owned(),
            entities: vec![
                entity(-4, 2, TextEntityType::Bold),
                entity(1, i32::MAX, TextEntityType::Italic),
                entity(9, 1, TextEntityType::Code),
                entity(0, 3, TextEntityType::Hashtag),
            ],
        };
        let document = ComposerDocument::from_formatted_text(&formatted);
        assert_eq!(document.ranges(), [styled(1..3, ComposerStyle::Italic)]);
    }

    #[test]
    fn a_bad_clipboard_value_gives_no_document() {
        assert_eq!(ComposerDocument::from_clipboard_json(b"not json"), None);
    }

    fn any_style() -> impl Strategy<Value = ComposerStyle> {
        prop_oneof![
            Just(ComposerStyle::Bold),
            Just(ComposerStyle::Italic),
            Just(ComposerStyle::Underline),
            Just(ComposerStyle::Strikethrough),
            Just(ComposerStyle::Spoiler),
            Just(ComposerStyle::Code),
            "(rust)?".prop_map(|language| ComposerStyle::Pre { language }),
            any::<bool>().prop_map(|expandable| ComposerStyle::Quote { expandable }),
            "[ab]\\.org".prop_map(|url| ComposerStyle::Link { url }),
        ]
    }

    fn any_document() -> impl Strategy<Value = ComposerDocument> {
        let range = (0..20usize, 0..20usize, any_style())
            .prop_map(|(start, length, style)| styled(start..start + length, style));
        ("[a é😀👍🏽\n]{0,24}", prop::collection::vec(range, 0..8))
            .prop_map(|(text, ranges)| ComposerDocument::new(text, ranges))
    }

    proptest! {
        #[test]
        fn a_document_survives_the_formatted_text(document in any_document()) {
            let formatted = document.to_formatted_text();
            prop_assert_eq!(ComposerDocument::from_formatted_text(&formatted), document);
        }

        #[test]
        fn a_document_survives_the_clipboard(document in any_document()) {
            let json = document.to_clipboard_json();
            prop_assert_eq!(
                ComposerDocument::from_clipboard_json(json.as_bytes()),
                Some(document)
            );
        }
    }
}
