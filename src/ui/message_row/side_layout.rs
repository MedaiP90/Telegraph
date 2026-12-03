// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphSideLayout`: limits the width of a bubble and puts it on its side.

use gtk::glib;
use gtk::prelude::*;

/// Largest width of a bubble in a wide window.
const MAX_BUBBLE_WIDTH: i32 = 480;
/// Largest share of the row that a bubble takes in a narrow window.
const MAX_BUBBLE_PERCENT: i32 = 85;

glib::wrapper! {
    /// Lays out one child. `halign` of the child tells the side: start or end.
    pub struct SideLayout(ObjectSubclass<imp::SideLayout>)
        @extends gtk::LayoutManager;
}

/// Returns the width of the child. The minimum of the child wins over the limits.
fn bubble_width(available: i32, minimum: i32, natural: i32) -> i32 {
    natural
        .min(MAX_BUBBLE_WIDTH)
        .min(available.saturating_mul(MAX_BUBBLE_PERCENT) / 100)
        .max(minimum)
}

/// Returns the child with its minimum and natural width.
fn child_widths(widget: &gtk::Widget) -> Option<(gtk::Widget, i32, i32)> {
    let child = widget.first_child()?;
    let (minimum, natural, ..) = child.measure(gtk::Orientation::Horizontal, -1);
    Some((child, minimum, natural))
}

mod imp {
    use gtk::glib;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;

    use super::{MAX_BUBBLE_WIDTH, bubble_width, child_widths};

    #[derive(Debug, Default)]
    pub struct SideLayout;

    #[glib::object_subclass]
    impl ObjectSubclass for SideLayout {
        const NAME: &'static str = "TelegraphSideLayout";
        type Type = super::SideLayout;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for SideLayout {}

    impl LayoutManagerImpl for SideLayout {
        fn request_mode(&self, _widget: &gtk::Widget) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(
            &self,
            widget: &gtk::Widget,
            orientation: gtk::Orientation,
            for_size: i32,
        ) -> (i32, i32, i32, i32) {
            let Some((child, minimum, natural)) = child_widths(widget) else {
                return (0, 0, -1, -1);
            };
            let capped = natural.min(MAX_BUBBLE_WIDTH).max(minimum);
            if orientation == gtk::Orientation::Horizontal {
                return (minimum, capped, -1, -1);
            }
            let width = if for_size < 0 {
                capped
            } else {
                bubble_width(for_size, minimum, natural)
            };
            let (height_min, height, ..) = child.measure(gtk::Orientation::Vertical, width);
            (height_min, height, -1, -1)
        }

        fn allocate(&self, widget: &gtk::Widget, width: i32, height: i32, _baseline: i32) {
            let Some((child, minimum, natural)) = child_widths(widget) else {
                return;
            };
            let child_width = bubble_width(width, minimum, natural);
            // The end side is on the left in a right-to-left layout.
            let is_right = (child.halign() == gtk::Align::End)
                != (widget.direction() == gtk::TextDirection::Rtl);
            let x = if is_right { width - child_width } else { 0 };
            child.size_allocate(&gtk::Allocation::new(x, 0, child_width, height), -1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_row_stops_at_the_largest_width() {
        assert_eq!(bubble_width(1000, 40, 900), MAX_BUBBLE_WIDTH);
    }

    #[test]
    fn a_narrow_row_keeps_free_space() {
        assert_eq!(bubble_width(300, 40, 900), 255);
    }

    #[test]
    fn a_short_bubble_keeps_its_width_but_never_less_than_its_minimum() {
        assert_eq!(bubble_width(300, 40, 100), 100);
        assert_eq!(bubble_width(300, 280, 900), 280);
    }
}
