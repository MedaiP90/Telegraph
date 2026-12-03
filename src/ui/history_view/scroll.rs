// SPDX-License-Identifier: GPL-3.0-or-later

//! The scroll rules of the history. They use no widgets.

use gtk::graphene;

/// A page loads when a visible row is nearer to an end of the window than this.
const EDGE_ITEMS: u32 = 15;
/// Pixels above the end that still count as the bottom.
const BOTTOM_TOLERANCE: f64 = 8.0;
/// A jump to the bottom is animated up to this number of view heights.
const ANIMATED_PAGES: f64 = 2.0;
/// The user saw a message if this part of its row is in view.
pub(super) const VIEWED_FRACTION: f32 = 0.5;
/// The user saw the entire part. The margin covers rounding of the bounds.
pub(super) const WHOLE_FRACTION: f32 = 0.999;

/// What the view knows about its position.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum ScrollState {
    /// The history opens or jumps. The position is not final.
    #[default]
    Loading,
    /// The view shows the newest message of the chat and follows new ones.
    AtBottom,
    /// The view shows older messages and does not move.
    Detached,
}

/// The scroll state machine of one history view.
#[derive(Debug, Default)]
pub(super) struct ScrollTracker {
    state: ScrollState,
    /// Scroll calls of the view that are not on screen yet.
    pending_scrolls: u32,
}

impl ScrollTracker {
    pub(super) fn state(&self) -> ScrollState {
        self.state
    }

    /// Returns `true` if the view does not move by itself.
    pub(super) fn is_settled(&self) -> bool {
        self.state != ScrollState::Loading && self.pending_scrolls == 0
    }

    /// Starts an open or a jump. Pending scrolls do not count any more.
    pub(super) fn load(&mut self) {
        *self = Self::default();
    }

    /// Ends an open or a jump.
    pub(super) fn settle(&mut self, is_at_bottom: bool) {
        self.state = if is_at_bottom {
            ScrollState::AtBottom
        } else {
            ScrollState::Detached
        };
    }

    /// Records a new position. Ignored while the view itself moves.
    pub(super) fn scrolled(&mut self, is_at_bottom: bool) {
        if self.is_settled() {
            self.settle(is_at_bottom);
        }
    }

    /// Returns `true` if the view must scroll to new rows. Then call `end_scroll`.
    pub(super) fn follow(&mut self) -> bool {
        let follows = self.state == ScrollState::AtBottom;
        if follows {
            self.pending_scrolls += 1;
        }
        follows
    }

    /// The user asks for the bottom. Call `end_scroll` when the view is there.
    pub(super) fn go_to_bottom(&mut self) {
        self.state = ScrollState::AtBottom;
        self.pending_scrolls += 1;
    }

    pub(super) fn end_scroll(&mut self) {
        self.pending_scrolls = self.pending_scrolls.saturating_sub(1);
    }

    /// The jump-to-bottom button shows when the newest message is not in view.
    pub(super) fn shows_jump_button(&self, has_newer: bool) -> bool {
        match self.state {
            ScrollState::Loading => false,
            ScrollState::AtBottom => has_newer,
            ScrollState::Detached => true,
        }
    }
}

/// The vertical position of the view, in pixels.
#[derive(Clone, Copy, Debug)]
pub(super) struct Viewport {
    pub(super) top: f64,
    pub(super) height: f64,
    pub(super) content_height: f64,
}

impl Viewport {
    /// Returns the `top` that shows the end of the content.
    pub(super) fn bottom_top(self) -> f64 {
        (self.content_height - self.height).max(0.0)
    }

    pub(super) fn is_at_bottom(self) -> bool {
        self.bottom_top() - self.top <= BOTTOM_TOLERANCE
    }

    /// Returns `true` if the bottom is near enough for an animation.
    pub(super) fn is_near_bottom(self) -> bool {
        self.bottom_top() - self.top <= ANIMATED_PAGES * self.height
    }
}

/// Where the view goes when the messages are there.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Target {
    Bottom,
    FirstUnread,
    Message(i64),
}

impl Target {
    /// Returns where a chat opens.
    pub(super) fn of_opened_chat(unread_count: i32, last_read_inbox_id: i64) -> Self {
        // Without a read message, there is no place to load around.
        if unread_count > 0 && last_read_inbox_id > 0 {
            Self::FirstUnread
        } else {
            Self::Bottom
        }
    }
}

/// Returns the part of the row that is in the view, from 0 to 1. A row that is taller
/// than the view counts against the view height, so that it can be seen in full.
pub(super) fn visible_fraction(row: &graphene::Rect, view: &graphene::Rect) -> f32 {
    let full = row.height().min(view.height());
    if full <= 0.0 {
        return 0.0;
    }
    let top = row.y().max(view.y());
    let bottom = (row.y() + row.height()).min(view.y() + view.height());
    ((bottom - top) / full).clamp(0.0, 1.0)
}

/// Returns `true` if the older page must load.
pub(super) fn is_near_start(first_visible: u32) -> bool {
    first_visible < EDGE_ITEMS
}

/// Returns `true` if the newer page must load.
pub(super) fn is_near_end(last_visible: u32, item_count: u32) -> bool {
    item_count.saturating_sub(last_visible) <= EDGE_ITEMS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at_bottom() -> ScrollTracker {
        let mut tracker = ScrollTracker::default();
        tracker.settle(true);
        tracker
    }

    fn viewport(top: f64) -> Viewport {
        Viewport {
            top,
            height: 100.0,
            content_height: 1000.0,
        }
    }

    #[test]
    fn a_loading_view_ignores_positions_and_new_rows() {
        let mut tracker = ScrollTracker::default();
        tracker.scrolled(true);
        assert_eq!(tracker.state(), ScrollState::Loading);
        assert!(!tracker.follow());
        assert!(!tracker.shows_jump_button(true));
    }

    #[test]
    fn a_view_at_the_bottom_follows_new_rows() {
        let mut tracker = at_bottom();
        assert!(tracker.follow());
        // The new row is below the view until the scroll ends.
        tracker.scrolled(false);
        assert_eq!(tracker.state(), ScrollState::AtBottom);
        tracker.end_scroll();
        tracker.scrolled(false);
        assert_eq!(tracker.state(), ScrollState::Detached);
    }

    #[test]
    fn a_detached_view_does_not_follow() {
        let mut tracker = at_bottom();
        tracker.scrolled(false);
        assert!(!tracker.follow());
        assert!(tracker.shows_jump_button(false));
    }

    #[test]
    fn the_button_shows_at_the_bottom_only_with_newer_messages() {
        let tracker = at_bottom();
        assert!(!tracker.shows_jump_button(false));
        assert!(tracker.shows_jump_button(true));
    }

    #[test]
    fn a_new_load_drops_the_pending_scrolls() {
        let mut tracker = at_bottom();
        tracker.go_to_bottom();
        tracker.load();
        tracker.settle(true);
        tracker.scrolled(false);
        assert_eq!(tracker.state(), ScrollState::Detached);
    }

    #[test]
    fn the_viewport_knows_its_distance_to_the_bottom() {
        assert!(viewport(895.0).is_at_bottom());
        assert!(!viewport(800.0).is_at_bottom());
        assert!(viewport(700.0).is_near_bottom());
        assert!(!viewport(699.0).is_near_bottom());
    }

    fn fraction(row_top: f32, row_height: f32) -> f32 {
        let row = graphene::Rect::new(0.0, row_top, 50.0, row_height);
        visible_fraction(&row, &graphene::Rect::new(0.0, 0.0, 50.0, 100.0))
    }

    #[test]
    fn a_row_inside_the_view_is_fully_visible() {
        assert!((fraction(10.0, 20.0) - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn a_row_over_an_edge_is_partly_visible() {
        assert!((fraction(-10.0, 40.0) - 0.75).abs() < f32::EPSILON);
        assert!((fraction(90.0, 40.0) - 0.25).abs() < f32::EPSILON);
    }

    #[test]
    fn a_row_outside_the_view_or_without_height_is_not_visible() {
        assert!(fraction(-40.0, 20.0) <= 0.0);
        assert!(fraction(120.0, 20.0) <= 0.0);
        assert!(fraction(10.0, 0.0) <= 0.0);
    }

    #[test]
    fn a_tall_row_that_fills_the_view_is_fully_visible() {
        assert!((fraction(-100.0, 400.0) - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn short_content_is_at_the_bottom() {
        let short = Viewport {
            top: 0.0,
            height: 100.0,
            content_height: 50.0,
        };
        assert!(short.is_at_bottom());
    }

    #[test]
    fn a_chat_opens_at_the_first_unread_message() {
        assert_eq!(Target::of_opened_chat(3, 10), Target::FirstUnread);
        assert_eq!(Target::of_opened_chat(0, 10), Target::Bottom);
        assert_eq!(Target::of_opened_chat(3, 0), Target::Bottom);
    }

    #[test]
    fn pages_load_within_15_rows_of_an_end() {
        assert!(is_near_start(14));
        assert!(!is_near_start(15));
        assert!(is_near_end(85, 100));
        assert!(!is_near_end(84, 100));
    }
}
