// SPDX-License-Identifier: GPL-3.0-or-later

//! The text tags of the formats. The name of a tag tells its style.

use gtk::prelude::*;
use gtk::{gdk, glib, pango};
use telegraph_core::{ComposerDocument, ComposerStyle, StyleRange};

const BOLD_WEIGHT: i32 = 700;
/// A quote starts to the right of the other lines. The margin of the view is 14.
const QUOTE_MARGIN: i32 = 28;
const SPOILER_ALPHA: f32 = 0.2;

/// Returns the name of the tag of a style. The part before `:` is the family.
fn tag_name(style: &ComposerStyle) -> String {
    match style {
        ComposerStyle::Bold => "bold".to_owned(),
        ComposerStyle::Italic => "italic".to_owned(),
        ComposerStyle::Underline => "underline".to_owned(),
        ComposerStyle::Strikethrough => "strikethrough".to_owned(),
        ComposerStyle::Spoiler => "spoiler".to_owned(),
        ComposerStyle::Code => "code".to_owned(),
        ComposerStyle::Pre { language } => format!("pre:{language}"),
        ComposerStyle::Quote { expandable: false } => "quote:".to_owned(),
        ComposerStyle::Quote { expandable: true } => "quote:expandable".to_owned(),
        ComposerStyle::Link { url } => format!("link:{url}"),
    }
}

/// Returns `None` for a tag that is not a format.
fn style_of_name(name: &str) -> Option<ComposerStyle> {
    let (family, value) = name.split_once(':').unwrap_or((name, ""));
    Some(match family {
        "bold" => ComposerStyle::Bold,
        "italic" => ComposerStyle::Italic,
        "underline" => ComposerStyle::Underline,
        "strikethrough" => ComposerStyle::Strikethrough,
        "spoiler" => ComposerStyle::Spoiler,
        "code" => ComposerStyle::Code,
        "pre" => ComposerStyle::Pre {
            language: value.to_owned(),
        },
        "quote" => ComposerStyle::Quote {
            expandable: value == "expandable",
        },
        "link" => ComposerStyle::Link {
            url: value.to_owned(),
        },
        _ => return None,
    })
}

fn style_of(tag: &gtk::TextTag) -> Option<ComposerStyle> {
    style_of_name(&tag.name()?)
}

/// Tells if the tag is a format of the family, for example `link` with any address.
fn is_in_family(tag: &gtk::TextTag, family: &str) -> bool {
    tag.name()
        .is_some_and(|name| name.split(':').next() == Some(family))
}

/// Returns the tag of the style. Creates it at the first use.
fn tag_for(view: &gtk::TextView, style: &ComposerStyle) -> gtk::TextTag {
    let table = view.buffer().tag_table();
    let name = tag_name(style);
    table.lookup(&name).unwrap_or_else(|| {
        let tag = gtk::TextTag::new(Some(&name));
        set_appearance(&tag, style);
        table.add(&tag);
        update_colors(view);
        tag
    })
}

fn set_appearance(tag: &gtk::TextTag, style: &ComposerStyle) {
    match style {
        ComposerStyle::Bold => tag.set_weight(BOLD_WEIGHT),
        ComposerStyle::Italic => tag.set_style(pango::Style::Italic),
        ComposerStyle::Underline | ComposerStyle::Link { .. } => {
            tag.set_underline(pango::Underline::Single);
        }
        ComposerStyle::Strikethrough => tag.set_strikethrough(true),
        // The color comes from the theme.
        ComposerStyle::Spoiler => {}
        ComposerStyle::Code | ComposerStyle::Pre { .. } => tag.set_family(Some("monospace")),
        ComposerStyle::Quote { .. } => tag.set_left_margin(QUOTE_MARGIN),
    }
}

/// Updates the tag colors of the view when the theme changes.
pub(super) fn follow_theme(view: &gtk::TextView) {
    let weak = view.downgrade();
    adw::StyleManager::default().connect_notify_local(None, move |_, _| {
        let weak = weak.clone();
        // The view has its new text color after the style update.
        glib::idle_add_local_once(move || {
            if let Some(view) = weak.upgrade() {
                update_colors(&view);
            }
        });
    });
}

/// Gives the tags the colors of the current theme.
fn update_colors(view: &gtk::TextView) {
    let text = view.color();
    let hidden = gdk::RGBA::new(text.red(), text.green(), text.blue(), SPOILER_ALPHA);
    let accent = adw::StyleManager::default().accent_color_rgba();
    view.buffer().tag_table().foreach(|tag| {
        if is_in_family(tag, "spoiler") {
            tag.set_background_rgba(Some(&hidden));
        } else if is_in_family(tag, "link") {
            tag.set_foreground_rgba(Some(&accent));
        }
    });
}

/// Returns the text between the iterators and its formats.
pub(super) fn read(
    buffer: &gtk::TextBuffer,
    start: &gtk::TextIter,
    end: &gtk::TextIter,
) -> ComposerDocument {
    let offset_of =
        |iter: &gtk::TextIter| usize::try_from(iter.offset() - start.offset()).unwrap_or_default();
    let mut ranges = Vec::new();
    let mut from = *start;
    // The tags do not change between two toggles.
    while from < *end {
        let mut to = from;
        to.forward_to_tag_toggle(None::<&gtk::TextTag>);
        if to > *end {
            to = *end;
        }
        let range = offset_of(&from)..offset_of(&to);
        ranges.extend(
            from.tags()
                .iter()
                .filter_map(style_of)
                .map(|style| StyleRange {
                    range: range.clone(),
                    style,
                }),
        );
        from = to;
    }
    ComposerDocument::new(buffer.text(start, end, false).into(), ranges)
}

/// Inserts the document at the cursor.
pub(super) fn insert_at_cursor(view: &gtk::TextView, document: &ComposerDocument) {
    let buffer = view.buffer();
    let first = buffer.iter_at_mark(&buffer.get_insert()).offset();
    buffer.insert_at_cursor(document.text());
    let iter_at = |offset: usize| {
        buffer.iter_at_offset(first.saturating_add(i32::try_from(offset).unwrap_or(i32::MAX)))
    };
    for StyleRange { range, style } in document.ranges() {
        let tag = tag_for(view, style);
        buffer.apply_tag(&tag, &iter_at(range.start), &iter_at(range.end));
    }
}

/// Tells if all the characters between the iterators have a format of the family.
pub(super) fn covers(start: &gtk::TextIter, end: &gtk::TextIter, family: &str) -> bool {
    let mut iter = *start;
    while iter < *end {
        if !iter.tags().iter().any(|tag| is_in_family(tag, family)) {
            return false;
        }
        if !iter.forward_to_tag_toggle(None::<&gtk::TextTag>) {
            break;
        }
    }
    start < end
}

/// Returns the first style of the family between the iterators.
pub(super) fn first_style(
    start: &gtk::TextIter,
    end: &gtk::TextIter,
    family: &str,
) -> Option<ComposerStyle> {
    let mut iter = *start;
    while iter < *end {
        let tag = iter
            .tags()
            .into_iter()
            .find(|tag| is_in_family(tag, family));
        if let Some(tag) = tag {
            return style_of(&tag);
        }
        if !iter.forward_to_tag_toggle(None::<&gtk::TextTag>) {
            break;
        }
    }
    None
}

/// Removes the formats of the family between the iterators. `None` removes all formats.
pub(super) fn remove(
    buffer: &gtk::TextBuffer,
    start: &gtk::TextIter,
    end: &gtk::TextIter,
    family: Option<&str>,
) {
    let mut tags = Vec::new();
    buffer.tag_table().foreach(|tag| {
        let is_wanted = match family {
            Some(family) => is_in_family(tag, family),
            None => style_of(tag).is_some(),
        };
        if is_wanted {
            tags.push(tag.clone());
        }
    });
    for tag in tags {
        buffer.remove_tag(&tag, start, end);
    }
}

/// Applies the style between the iterators.
pub(super) fn apply(
    view: &gtk::TextView,
    start: &gtk::TextIter,
    end: &gtk::TextIter,
    style: &ComposerStyle,
) {
    let tag = tag_for(view, style);
    view.buffer().apply_tag(&tag, start, end);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tag_name_keeps_the_style() {
        let styles = [
            ComposerStyle::Bold,
            ComposerStyle::Pre {
                language: String::new(),
            },
            ComposerStyle::Quote { expandable: true },
            ComposerStyle::Quote { expandable: false },
            ComposerStyle::Link {
                url: "https://telegram.org:443".to_owned(),
            },
        ];
        for style in styles {
            assert_eq!(style_of_name(&tag_name(&style)), Some(style));
        }
        assert_eq!(style_of_name("gtksourceview:other"), None);
    }
}
