// SPDX-License-Identifier: GPL-3.0-or-later

//! What the gestures that answer a message mean: a double click and a swipe. The row
//! connects them to its widgets.

use std::cell::Cell;

use adw::prelude::*;
use gtk::gdk;

use crate::ui::avatar::TelegraphAvatar;
use crate::ui::formatted_text::TelegraphFormattedText;

/// A swipe of this length answers the message, in pixels.
const SWIPE_THRESHOLD: f64 = 64.0;
/// A shorter movement can still become a scroll, in pixels.
const SWIPE_SLOP: f64 = 16.0;

/// What the movement of a finger means.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Drag {
    /// Too short to tell.
    Undecided,
    /// A scroll, or a swipe in the other direction.
    Other,
    /// A swipe to the start side. The progress is from 0 to 1.
    Reply(f64),
}

/// How far the finger that touches a message is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum State {
    /// No finger can swipe.
    #[default]
    Idle,
    /// A finger touches the message. The movement can still be a scroll.
    Pressed { message_id: i64 },
    /// The swipe owns the finger.
    Swiping { message_id: i64, progress: f64 },
}

/// Follows one swipe to reply.
#[derive(Debug, Default)]
pub(super) struct ReplySwipe {
    state: Cell<State>,
}

impl ReplySwipe {
    /// A finger touches a message that the user can answer.
    pub(super) fn press(&self, message_id: i64) {
        self.state.set(State::Pressed { message_id });
    }

    /// Follows the finger to its offset from the point where it touched. Returns the
    /// new state of the gesture, if it changes.
    pub(super) fn drag_to(&self, x: f64, y: f64, is_rtl: bool) -> Option<gtk::EventSequenceState> {
        let (message_id, is_swiping) = match self.state.get() {
            State::Idle => return None,
            State::Pressed { message_id } => (message_id, false),
            State::Swiping { message_id, .. } => (message_id, true),
        };
        let swiping = |progress| State::Swiping {
            message_id,
            progress,
        };
        match drag(x, y, is_rtl) {
            Drag::Reply(progress) => {
                self.state.set(swiping(progress));
                Some(gtk::EventSequenceState::Claimed)
            }
            // The finger came back after the swipe started.
            _ if is_swiping => {
                self.state.set(swiping(0.0));
                None
            }
            Drag::Other => {
                self.cancel();
                Some(gtk::EventSequenceState::Denied)
            }
            Drag::Undecided => None,
        }
    }

    /// Returns the progress to show, from 0 to 1. `None` if there is no swipe.
    pub(super) fn progress(&self) -> Option<f64> {
        match self.state.get() {
            State::Swiping { progress, .. } => Some(progress),
            State::Idle | State::Pressed { .. } => None,
        }
    }

    /// The finger leaves. Returns the message to answer, if the swipe is long enough.
    pub(super) fn release(&self) -> Option<i64> {
        match self.state.take() {
            State::Swiping {
                message_id,
                progress,
            } if progress >= 1.0 => Some(message_id),
            State::Idle | State::Pressed { .. } | State::Swiping { .. } => None,
        }
    }

    pub(super) fn cancel(&self) {
        self.state.take();
    }
}

/// Tells if a click is the second click of a mouse. A touchscreen has the swipe.
pub(super) fn is_mouse_double_click(n_press: i32, gesture: &gtk::GestureClick) -> bool {
    let is_touch = gesture
        .current_event_device()
        .is_some_and(|device| device.source() == gdk::InputSource::Touchscreen);
    n_press == 2 && !is_touch
}

/// Tells if the widget at the point uses a click for itself. The text selects a word
/// on a double click.
pub(super) fn has_own_click(parent: &impl IsA<gtk::Widget>, x: f64, y: f64) -> bool {
    let picked = parent.pick(x, y, gtk::PickFlags::DEFAULT);
    std::iter::successors(picked, gtk::Widget::parent).any(|widget| {
        widget.is::<TelegraphFormattedText>()
            || widget.is::<TelegraphAvatar>()
            || widget.is::<gtk::Button>()
    })
}

/// Reads the offset of a finger from the point where it touched.
fn drag(x: f64, y: f64, is_rtl: bool) -> Drag {
    let toward_start = if is_rtl { x } else { -x };
    if toward_start > SWIPE_SLOP && toward_start > y.abs() {
        Drag::Reply((toward_start / SWIPE_THRESHOLD).min(1.0))
    } else if x.abs() > SWIPE_SLOP || y.abs() > SWIPE_SLOP {
        Drag::Other
    } else {
        Drag::Undecided
    }
}

#[cfg(test)]
mod tests {
    use gtk::EventSequenceState::{Claimed, Denied};

    use super::*;

    fn pressed() -> ReplySwipe {
        let swipe = ReplySwipe::default();
        swipe.press(7);
        swipe
    }

    #[test]
    fn a_swipe_to_the_start_side_replies_at_the_threshold() {
        assert_eq!(drag(-32.0, 4.0, false), Drag::Reply(0.5));
        assert_eq!(drag(-90.0, 4.0, false), Drag::Reply(1.0));
        assert_eq!(drag(64.0, 0.0, true), Drag::Reply(1.0));
    }

    #[test]
    fn a_scroll_or_the_other_direction_is_no_swipe() {
        assert_eq!(drag(-20.0, 40.0, false), Drag::Other);
        assert_eq!(drag(40.0, 0.0, false), Drag::Other);
        assert_eq!(drag(-8.0, 8.0, false), Drag::Undecided);
    }

    #[test]
    fn a_long_swipe_answers_its_message_one_time() {
        let swipe = pressed();
        assert_eq!(swipe.drag_to(-8.0, 0.0, false), None);
        assert_eq!(swipe.drag_to(-64.0, 0.0, false), Some(Claimed));
        assert_eq!(swipe.release(), Some(7));
        assert_eq!(swipe.release(), None);
    }

    #[test]
    fn a_finger_that_comes_back_does_not_answer() {
        let swipe = pressed();
        swipe.drag_to(-64.0, 0.0, false);
        assert_eq!(swipe.drag_to(0.0, 40.0, false), None);
        assert_eq!(swipe.progress(), Some(0.0));
        assert_eq!(swipe.release(), None);
    }

    #[test]
    fn a_scroll_ends_the_swipe() {
        let swipe = pressed();
        assert_eq!(swipe.drag_to(0.0, 40.0, false), Some(Denied));
        assert_eq!(swipe.drag_to(-64.0, 0.0, false), None);
        assert_eq!(swipe.progress(), None);
    }
}
