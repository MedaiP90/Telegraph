// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphSpoilerLabel`: a label that blurs its hidden parts (D-054).

use std::ops::Range;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, graphene, pango};

use super::wrapped_layout;

/// Space below a line for its underline, in pixels.
const UNDERLINE_SPACE: i32 = 2;
/// A blur of this radius makes text of the normal size unreadable.
const BLUR_RADIUS: f64 = 12.0;

glib::wrapper! {
    /// Shows one `GtkLabel`. It blurs the byte ranges of its text that are hidden, and it
    /// can show only the first lines.
    pub struct SpoilerLabel(ObjectSubclass<imp::SpoilerLabel>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl SpoilerLabel {
    /// Creates the widget for the label. `hidden` has byte ranges of the label text.
    pub fn new(label: &gtk::Label, hidden: Vec<Range<usize>>) -> Self {
        let widget: Self = glib::Object::new();
        label.set_parent(&widget);
        widget.imp().hidden.replace(hidden);
        widget
    }

    /// Shows only the first lines of the label. `None` shows all of them.
    pub fn set_max_lines(&self, lines: Option<usize>) {
        self.imp().max_lines.set(lines);
        self.queue_resize();
    }

    /// Returns the label that the widget shows.
    pub fn label(&self) -> Option<gtk::Label> {
        self.first_child().and_downcast()
    }
}

/// Returns the height of the first lines of the label at the width.
fn lines_height(label: &gtk::Label, width: i32, lines: usize) -> i32 {
    let mut iter = wrapped_layout(label, width).iter();
    for _ in 1..lines {
        if !iter.next_line() {
            break;
        }
    }
    let (_, bottom) = iter.line_yrange();
    (bottom + pango::SCALE - 1) / pango::SCALE
}

/// Returns the areas of the widget that cover the hidden text, one or more per line.
fn hidden_areas(label: &gtk::Label, hidden: &[Range<usize>]) -> Vec<graphene::Rect> {
    let layout = label.layout();
    let (left, top) = label.layout_offsets();
    let text = layout.text();
    let characters = text
        .char_indices()
        .filter(|(index, _)| hidden.iter().any(|range| range.contains(index)));
    let areas = characters.filter_map(|(index, _)| {
        let place = layout.index_to_pos(i32::try_from(index).ok()?);
        // A right-to-left character has a negative width.
        let start = place.x().min(place.x() + place.width());
        Some(Area {
            left: left + start / pango::SCALE,
            right: left + (start + place.width().abs()) / pango::SCALE + 1,
            top: top + place.y() / pango::SCALE,
            height: place.height() / pango::SCALE + UNDERLINE_SPACE,
        })
    });
    join(areas).into_iter().map(Area::rect).collect()
}

/// A part of one line, in pixels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Area {
    left: i32,
    right: i32,
    top: i32,
    height: i32,
}

impl Area {
    /// Tells if the two areas are on one line and have no space between them.
    fn touches(self, other: Self) -> bool {
        self.top == other.top && self.left <= other.right && other.left <= self.right
    }

    #[expect(clippy::cast_precision_loss, reason = "pixel positions are small")]
    fn rect(self) -> graphene::Rect {
        graphene::Rect::new(
            self.left as f32,
            self.top as f32,
            (self.right - self.left) as f32,
            self.height as f32,
        )
    }
}

/// Joins the areas of characters that follow each other. The blur then has no seams.
fn join(areas: impl IntoIterator<Item = Area>) -> Vec<Area> {
    let mut joined: Vec<Area> = Vec::new();
    for area in areas {
        match joined.last_mut() {
            Some(last) if last.touches(area) => {
                last.left = last.left.min(area.left);
                last.right = last.right.max(area.right);
                last.height = last.height.max(area.height);
            }
            _ => joined.push(area),
        }
    }
    joined
}

mod imp {
    use std::cell::{Cell, RefCell};
    use std::ops::Range;

    use gtk::prelude::*;
    use gtk::subclass::prelude::*;
    use gtk::{gdk, glib, graphene, gsk};

    use super::{BLUR_RADIUS, hidden_areas, lines_height};

    #[derive(Debug, Default)]
    pub struct SpoilerLabel {
        pub(super) hidden: RefCell<Vec<Range<usize>>>,
        pub(super) max_lines: Cell<Option<usize>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for SpoilerLabel {
        const NAME: &'static str = "TelegraphSpoilerLabel";
        type Type = super::SpoilerLabel;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for SpoilerLabel {
        fn constructed(&self) {
            self.parent_constructed();
            // The label can be higher than the widget.
            self.obj().set_overflow(gtk::Overflow::Hidden);
        }

        fn dispose(&self) {
            if let Some(label) = self.obj().first_child() {
                label.unparent();
            }
        }
    }

    impl WidgetImpl for SpoilerLabel {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let Some(label) = self.obj().label() else {
                return (0, 0, -1, -1);
            };
            let (minimum, natural, ..) = label.measure(orientation, for_size);
            match self.max_lines.get() {
                Some(lines) if orientation == gtk::Orientation::Vertical => {
                    let height = lines_height(&label, for_size, lines).min(natural);
                    (height, height, -1, -1)
                }
                _ => (minimum, natural, -1, -1),
            }
        }

        fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
            let Some(label) = self.obj().label() else {
                return;
            };
            let (_, full, ..) = label.measure(gtk::Orientation::Vertical, width);
            label.size_allocate(&gtk::Allocation::new(0, 0, width, full.max(height)), -1);
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let Some(label) = widget.label() else {
                return;
            };
            let areas = hidden_areas(&label, &self.hidden.borrow());
            if areas.is_empty() {
                widget.snapshot_child(&label, snapshot);
                return;
            }
            // The label without the hidden areas. Only the alpha of the mask counts.
            snapshot.push_mask(gsk::MaskMode::InvertedAlpha);
            for area in &areas {
                snapshot.append_color(&gdk::RGBA::BLACK, area);
            }
            snapshot.pop();
            widget.snapshot_child(&label, snapshot);
            snapshot.pop();
            // Then each hidden area, blurred.
            for area in &areas {
                let clip: &graphene::Rect = area;
                snapshot.push_clip(clip);
                snapshot.push_blur(BLUR_RADIUS);
                widget.snapshot_child(&label, snapshot);
                snapshot.pop();
                snapshot.pop();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(left: i32, right: i32, top: i32) -> Area {
        Area {
            left,
            right,
            top,
            height: 10,
        }
    }

    #[test]
    fn areas_join_only_if_they_touch_on_one_line() {
        let areas = [
            area(0, 5, 0),
            area(4, 9, 0),
            area(20, 25, 0),
            area(25, 30, 10),
        ];
        assert_eq!(
            join(areas),
            vec![area(0, 9, 0), area(20, 25, 0), area(25, 30, 10)]
        );
    }
}
