// SPDX-License-Identifier: GPL-3.0-or-later

//! Converts a `TDLib` formatted text to Pango markup.

use std::ops::Range;

use tdlib_rs::enums::TextEntityType;
use tdlib_rs::types::{FormattedText, TextEntity};

/// Effect of an entity on its part of the text.
enum Style {
    Bold,
    Italic,
    Link(String),
}

/// A style and the bytes of the text that it covers.
struct Span {
    range: Range<usize>,
    style: Style,
}

/// Returns the Pango markup of the text for a `GtkLabel`. All text is escaped.
///
/// Bold, italic, URL, and text URL entities have an effect. Other entities stay plain text.
#[must_use]
pub fn pango_markup(formatted: &FormattedText) -> String {
    let text = formatted.text.as_str();
    let spans: Vec<Span> = formatted
        .entities
        .iter()
        .filter_map(|entity| span(text, entity))
        .collect();

    // The styles do not change between two boundaries.
    let mut boundaries: Vec<usize> = spans
        .iter()
        .flat_map(|span| [span.range.start, span.range.end])
        .chain([0, text.len()])
        .collect();
    boundaries.sort_unstable();
    boundaries.dedup();

    let mut markup = String::with_capacity(text.len());
    let mut open_link: Option<&str> = None;
    for edge in boundaries.windows(2) {
        let (start, end) = (edge[0], edge[1]);
        let styles = || {
            spans
                .iter()
                .filter(move |span| span.range.start <= start && end <= span.range.end)
                .map(|span| &span.style)
        };
        // Pango does not permit a link in a link. The first one wins.
        let link = styles().find_map(|style| match style {
            Style::Link(url) => Some(url.as_str()),
            Style::Bold | Style::Italic => None,
        });
        // The link is the outer tag, so that overlapping styles do not split it.
        if link != open_link {
            if open_link.is_some() {
                markup.push_str("</a>");
            }
            if let Some(url) = link {
                markup.push_str("<a href=\"");
                push_escaped(&mut markup, url);
                markup.push_str("\">");
            }
            open_link = link;
        }
        let bold = styles().any(|style| matches!(style, Style::Bold));
        let italic = styles().any(|style| matches!(style, Style::Italic));
        if bold {
            markup.push_str("<b>");
        }
        if italic {
            markup.push_str("<i>");
        }
        push_escaped(&mut markup, &text[start..end]);
        if italic {
            markup.push_str("</i>");
        }
        if bold {
            markup.push_str("</b>");
        }
    }
    if open_link.is_some() {
        markup.push_str("</a>");
    }
    markup
}

/// Returns `None` if the entity has no effect on the markup.
fn span(text: &str, entity: &TextEntity) -> Option<Span> {
    let offset = usize::try_from(entity.offset).ok()?;
    let length = usize::try_from(entity.length).ok()?;
    let range = byte_index(text, offset)..byte_index(text, offset.saturating_add(length));
    if range.is_empty() {
        return None;
    }
    let style = match &entity.r#type {
        TextEntityType::Bold => Style::Bold,
        TextEntityType::Italic => Style::Italic,
        TextEntityType::Url => Style::Link(absolute_url(&text[range.clone()])),
        TextEntityType::TextUrl(link) => Style::Link(link.url.clone()),
        _ => return None,
    };
    Some(Span { range, style })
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

fn push_escaped(markup: &mut String, text: &str) {
    for character in text.chars() {
        match character {
            '&' => markup.push_str("&amp;"),
            '<' => markup.push_str("&lt;"),
            '>' => markup.push_str("&gt;"),
            '"' => markup.push_str("&quot;"),
            '\'' => markup.push_str("&apos;"),
            _ => markup.push(character),
        }
    }
}

#[cfg(test)]
mod tests {
    use tdlib_rs::types::TextEntityTypeTextUrl;

    use super::*;

    fn markup(text: &str, entities: Vec<(i32, i32, TextEntityType)>) -> String {
        pango_markup(&FormattedText {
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

    fn text_url(url: &str) -> TextEntityType {
        TextEntityType::TextUrl(TextEntityTypeTextUrl {
            url: url.to_owned(),
        })
    }

    #[test]
    fn pango_markup_escapes_plain_text() {
        assert_eq!(
            markup(r#"<b>&"'</b>"#, Vec::new()),
            "&lt;b&gt;&amp;&quot;&apos;&lt;/b&gt;"
        );
    }

    #[test]
    fn pango_markup_converts_bold_and_italic() {
        assert_eq!(
            markup(
                "one two",
                vec![(0, 3, TextEntityType::Bold), (4, 3, TextEntityType::Italic)]
            ),
            "<b>one</b> <i>two</i>"
        );
    }

    #[test]
    fn pango_markup_adds_a_scheme_to_a_bare_url() {
        assert_eq!(
            markup("telegram.org", vec![(0, 12, TextEntityType::Url)]),
            r#"<a href="https://telegram.org">telegram.org</a>"#
        );
        assert_eq!(
            markup("tg://x", vec![(0, 6, TextEntityType::Url)]),
            r#"<a href="tg://x">tg://x</a>"#
        );
    }

    #[test]
    fn pango_markup_escapes_the_address_of_a_text_url() {
        assert_eq!(
            markup("here", vec![(0, 4, text_url(r#"https://a.b/?x="&y"#))]),
            r#"<a href="https://a.b/?x=&quot;&amp;y">here</a>"#
        );
    }

    #[test]
    fn pango_markup_nests_overlapping_entities_correctly() {
        assert_eq!(
            markup(
                "abcdef",
                vec![(0, 4, TextEntityType::Bold), (2, 4, TextEntityType::Italic)]
            ),
            "<b>ab</b><b><i>cd</i></b><i>ef</i>"
        );
    }

    #[test]
    fn pango_markup_keeps_a_link_whole_across_a_style_change() {
        assert_eq!(
            markup(
                "abcd",
                vec![(2, 2, TextEntityType::Bold), (0, 4, text_url("u:"))]
            ),
            r#"<a href="u:">ab<b>cd</b></a>"#
        );
    }

    #[test]
    fn pango_markup_reads_offsets_as_utf16_units() {
        // "😀" has 2 UTF-16 units and 4 bytes. "é" has 1 unit and 2 bytes.
        assert_eq!(
            markup("😀é bold", vec![(4, 4, TextEntityType::Bold)]),
            "😀é <b>bold</b>"
        );
    }

    #[test]
    fn pango_markup_never_splits_a_character() {
        assert_eq!(
            markup("😀x", vec![(1, 2, TextEntityType::Bold)]),
            "😀<b>x</b>"
        );
    }

    #[test]
    fn pango_markup_ignores_invalid_ranges() {
        let entities = vec![
            (-1, 2, TextEntityType::Bold),
            (0, -1, TextEntityType::Bold),
            (9, 2, TextEntityType::Bold),
            (1, i32::MAX, TextEntityType::Italic),
        ];
        assert_eq!(markup("ab", entities), "a<i>b</i>");
    }

    #[test]
    fn pango_markup_keeps_unsupported_entities_as_text() {
        assert_eq!(
            markup("#tag", vec![(0, 4, TextEntityType::Hashtag)]),
            "#tag"
        );
    }
}
