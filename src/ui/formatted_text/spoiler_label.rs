// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphSpoilerLabel`: a label that blurs its hidden parts (D-054).

use std::ops::Range;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, graphene, pango};

/// Space below a line for its underline, in pixels.
const UNDERLINE_SPACE: i32 = 2;
/// A blur of this radius makes text of the normal size unreadable.
const BLUR_RADIUS: f64 = 12.0;

glib::wrapper! {
    /// Shows one `GtkLabel` and blurs the byte ranges of its text that are hidden.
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

    /// Returns the label that the widget shows.
    pub fn label(&self) -> Option<gtk::Label> {
        self.first_child().and_downcast()
    }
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
    use std::cell::RefCell;
    use std::ops::Range;

    use gtk::prelude::*;
    use gtk::subclass::prelude::*;
    use gtk::{gdk, glib, graphene, gsk};

    use super::{BLUR_RADIUS, hidden_areas};

    #[derive(Debug, Default)]
    pub struct SpoilerLabel {
        pub(super) hidden: RefCell<Vec<Range<usize>>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for SpoilerLabel {
        const NAME: &'static str = "TelegraphSpoilerLabel";
        type Type = super::SpoilerLabel;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_layout_manager_type::<gtk::BinLayout>();
        }
    }

    impl ObjectImpl for SpoilerLabel {
        fn dispose(&self) {
            if let Some(label) = self.obj().first_child() {
                label.unparent();
            }
        }
    }

    impl WidgetImpl for SpoilerLabel {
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
