// SPDX-License-Identifier: GPL-3.0-or-later

//! Converts the spans of a paragraph to Pango markup.

use std::ops::Range;

use super::blocks::{Link, Span, Style};

/// `href` of every hidden spoiler.
const SPOILER_HREF: &str = "spoiler:";

/// An active part of a paragraph.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LinkRange {
    /// Bytes of the plain text, which is the text that the label shows.
    pub range: Range<usize>,
    /// Value that the label reports when the user activates the part.
    pub href: String,
    /// What the activation does.
    pub link: Link,
}

/// Returns the Pango markup of the spans for a `GtkLabel`, and its active parts. All text
/// is escaped.
///
/// A span with the spoiler flag is a spoiler link, also if it has a link of its own. Remove
/// the flag to show the spoiler.
#[must_use]
pub fn to_pango_markup(spans: &[Span]) -> (String, Vec<LinkRange>) {
    let mut markup = String::new();
    let mut links: Vec<LinkRange> = Vec::new();
    let mut open: Option<Link> = None;
    let mut position = 0;
    for span in spans {
        let link = if span.style.spoiler {
            Some(Link::Spoiler)
        } else {
            span.link.clone()
        };
        let end = position + span.text.len();
        // The link is the outer tag, so that a change of style does not split it.
        if link == open {
            if let Some(last) = links.last_mut().filter(|_| link.is_some()) {
                last.range.end = end;
            }
        } else {
            if open.is_some() {
                markup.push_str("</a>");
            }
            if let Some(link) = &link {
                let href = href(link);
                markup.push_str("<a href=\"");
                push_escaped(&mut markup, &href);
                markup.push_str("\">");
                links.push(LinkRange {
                    range: position..end,
                    href,
                    link: link.clone(),
                });
            }
            open = link;
        }
        push_styled(&mut markup, &span.text, span.style);
        position = end;
    }
    if open.is_some() {
        markup.push_str("</a>");
    }
    (markup, links)
}

/// The "Copy Link Address" item of the label copies this value.
fn href(link: &Link) -> String {
    match link {
        Link::Url { url, .. } => url.clone(),
        Link::User(id) => format!("tg://user?id={id}"),
        Link::Username(name) => format!("@{name}"),
        Link::Hashtag(tag) | Link::Cashtag(tag) => tag.clone(),
        Link::BotCommand(command) => command.clone(),
        Link::Email(address) => format!("mailto:{address}"),
        Link::Phone(number) => format!("tel:{}", number.replace(' ', "")),
        Link::Spoiler => SPOILER_HREF.to_owned(),
    }
}

fn push_styled(markup: &mut String, text: &str, style: Style) {
    let tags = [
        (style.bold, "b"),
        (style.italic, "i"),
        (style.underline, "u"),
        (style.strikethrough, "s"),
        (style.code, "tt"),
    ];
    let active = || tags.iter().filter(|(on, _)| *on).map(|(_, tag)| tag);
    for tag in active() {
        markup.extend(["<", tag, ">"]);
    }
    push_escaped(markup, text);
    for tag in active().rev() {
        markup.extend(["</", tag, ">"]);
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
            // A C string ends at a NUL.
            '\0' => {}
            _ => markup.push(character),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(text: &str) -> Span {
        Span {
            text: text.to_owned(),
            ..Span::default()
        }
    }

    fn link(text: &str, url: &str) -> Span {
        Span {
            link: Some(Link::Url {
                url: url.to_owned(),
                needs_confirmation: false,
            }),
            ..span(text)
        }
    }

    fn markup(spans: &[Span]) -> String {
        to_pango_markup(spans).0
    }

    #[test]
    fn plain_text_is_escaped() {
        assert_eq!(
            markup(&[span("<b>&\"'</b>\0")]),
            "&lt;b&gt;&amp;&quot;&apos;&lt;/b&gt;"
        );
    }

    #[test]
    fn the_address_of_a_link_is_escaped() {
        assert_eq!(
            markup(&[link("here", r#"https://a.b/?x="&y"#)]),
            r#"<a href="https://a.b/?x=&quot;&amp;y">here</a>"#
        );
    }

    #[test]
    fn styles_close_in_the_reverse_order() {
        let mut styled = span("x");
        styled.style = Style {
            bold: true,
            italic: true,
            underline: true,
            strikethrough: true,
            spoiler: false,
            code: true,
        };
        assert_eq!(markup(&[styled]), "<b><i><u><s><tt>x</tt></s></u></i></b>");
    }

    #[test]
    fn a_link_stays_whole_across_a_style_change() {
        let mut bold = link("cd", "u:");
        bold.style.bold = true;
        let (markup, links) = to_pango_markup(&[link("ab", "u:"), bold, span("e")]);
        assert_eq!(markup, r#"<a href="u:">ab<b>cd</b></a>e"#);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].range, 0..4);
    }

    #[test]
    fn a_hidden_spoiler_covers_the_link_in_it() {
        let mut hidden = link("ab", "u:");
        hidden.style.spoiler = true;
        let (markup, links) = to_pango_markup(&[span("é"), hidden]);
        assert_eq!(markup, r#"é<a href="spoiler:">ab</a>"#);
        assert_eq!(links[0].link, Link::Spoiler);
        assert_eq!(links[0].range, 2..4);
    }
}
