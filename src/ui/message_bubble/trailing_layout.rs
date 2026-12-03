// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphTrailingLayout`: puts the metadata at the end of the last line of a text.

use gtk::prelude::*;
use gtk::{glib, pango};

use crate::ui::formatted_text::TelegraphFormattedText;

/// Space between the last word and the metadata.
const METADATA_GAP: i32 = 12;

glib::wrapper! {
    /// Lays out a `TelegraphFormattedText` (the first child) and its metadata (the last
    /// child).
    ///
    /// The metadata shares the last line of the last paragraph if it fits there. Otherwise,
    /// or after a code block or a quote, it goes below the text.
    pub struct TrailingLayout(ObjectSubclass<imp::TrailingLayout>)
        @extends gtk::LayoutManager;
}

/// Returns the text and the metadata. The template of the bubble gives both.
fn children(widget: &gtk::Widget) -> Option<(TelegraphFormattedText, gtk::Widget)> {
    let text = widget
        .first_child()
        .and_downcast::<TelegraphFormattedText>()?;
    Some((text, widget.last_child()?))
}

/// Returns the width of the last line of the text at the width. -1 for no limit.
fn last_line_width(text: &gtk::Label, width: i32) -> i32 {
    // The copy keeps the styles, which change the width.
    let layout = text.layout().copy();
    layout.set_width(if width >= 0 {
        width.saturating_mul(pango::SCALE)
    } else {
        -1
    });
    layout
        .line_readonly(layout.line_count() - 1)
        .map_or(0, |line| line.pixel_extents().1.width())
}

/// Tells if the last paragraph runs in the direction of the widget. Only then is its
/// free space at the end side, where the metadata goes.
fn ends_at_end_side(text: &gtk::Label) -> bool {
    let content = text.text();
    let last = content.rsplit('\n').next().unwrap_or_default();
    let opposite = match text.direction() {
        gtk::TextDirection::Rtl => pango::Direction::Ltr,
        _ => pango::Direction::Rtl,
    };
    pango::find_base_dir(last) != opposite
}

fn fits_last_line(width: i32, last_line: i32, metadata: i32) -> bool {
    last_line + METADATA_GAP + metadata <= width
}

/// Returns the width that shows the text and the metadata without extra line breaks.
fn natural_width(text: &TelegraphFormattedText, metadata: i32) -> i32 {
    let (_, text_width, ..) = text.measure(gtk::Orientation::Horizontal, -1);
    match text.last_paragraph().filter(ends_at_end_side) {
        Some(last) => text_width.max(last_line_width(&last, -1) + METADATA_GAP + metadata),
        None => text_width.max(metadata),
    }
}

/// The heights of the two children at one width, and if they share a line.
struct Heights {
    text: i32,
    metadata: i32,
    is_shared: bool,
}

impl Heights {
    fn at(text: &TelegraphFormattedText, metadata: &gtk::Widget, width: i32) -> Self {
        let (_, metadata_width, ..) = metadata.measure(gtk::Orientation::Horizontal, -1);
        Self {
            text: text.measure(gtk::Orientation::Vertical, width).1,
            metadata: metadata.measure(gtk::Orientation::Vertical, -1).1,
            is_shared: text
                .last_paragraph()
                .filter(ends_at_end_side)
                .is_some_and(|last| {
                    fits_last_line(width, last_line_width(&last, width), metadata_width)
                }),
        }
    }

    fn total(&self) -> i32 {
        if self.is_shared {
            self.text.max(self.metadata)
        } else {
            self.text + self.metadata
        }
    }
}

mod imp {
    use gtk::glib;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;

    use super::{Heights, children, natural_width};

    #[derive(Debug, Default)]
    pub struct TrailingLayout;

    #[glib::object_subclass]
    impl ObjectSubclass for TrailingLayout {
        const NAME: &'static str = "TelegraphTrailingLayout";
        type Type = super::TrailingLayout;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for TrailingLayout {}

    impl LayoutManagerImpl for TrailingLayout {
        fn request_mode(&self, _widget: &gtk::Widget) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(
            &self,
            widget: &gtk::Widget,
            orientation: gtk::Orientation,
            for_size: i32,
        ) -> (i32, i32, i32, i32) {
            let Some((text, metadata)) = children(widget) else {
                return (0, 0, -1, -1);
            };
            let (text_min, ..) = text.measure(gtk::Orientation::Horizontal, -1);
            let (metadata_min, metadata_width, ..) =
                metadata.measure(gtk::Orientation::Horizontal, -1);
            let minimum = text_min.max(metadata_min);
            if orientation == gtk::Orientation::Horizontal {
                let natural = natural_width(&text, metadata_width).max(minimum);
                return (minimum, natural, -1, -1);
            }
            let width = if for_size < 0 {
                natural_width(&text, metadata_width)
            } else {
                for_size
            };
            let height = Heights::at(&text, &metadata, width.max(minimum)).total();
            (height, height, -1, -1)
        }

        fn allocate(&self, widget: &gtk::Widget, width: i32, height: i32, _baseline: i32) {
            let Some((text, metadata)) = children(widget) else {
                return;
            };
            let heights = Heights::at(&text, &metadata, width);
            text.size_allocate(&gtk::Allocation::new(0, 0, width, heights.text), -1);
            let (_, metadata_width, ..) = metadata.measure(gtk::Orientation::Horizontal, -1);
            let metadata_width = metadata_width.min(width);
            let x = if widget.direction() == gtk::TextDirection::Rtl {
                0
            } else {
                width - metadata_width
            };
            let y = height - heights.metadata;
            let place = gtk::Allocation::new(x, y, metadata_width, heights.metadata);
            metadata.size_allocate(&place, -1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_metadata_needs_a_gap_after_the_last_line() {
        assert!(fits_last_line(100, 50, 100 - 50 - METADATA_GAP));
        assert!(!fits_last_line(100, 50, 101 - 50 - METADATA_GAP));
    }
}
