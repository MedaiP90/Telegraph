// SPDX-License-Identifier: GPL-3.0-or-later

//! The format buttons for touch. A mouse user has the context menu.

use std::cell::Cell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, glib};

/// A popover above the selection of a text view, only after a touch.
#[derive(Debug)]
pub(super) struct TouchToolbar {
    popover: gtk::Popover,
    /// The last press came from a touch screen.
    is_touch: Rc<Cell<bool>>,
}

impl TouchToolbar {
    /// Attaches the popover to the view. Call `unparent` when the view is disposed.
    pub(super) fn new(view: &gtk::TextView, popover: gtk::Popover) -> Self {
        popover.set_parent(view);
        let is_touch = Rc::new(Cell::new(false));
        view.add_controller(press_watcher(Rc::clone(&is_touch)));
        Self { popover, is_touch }
    }

    /// Shows the popover at the start of the selection, or hides it.
    pub(super) fn update(&self, view: &gtk::TextView) {
        match view.buffer().selection_bounds() {
            Some((start, _)) if self.is_touch.get() => {
                let place = view.iter_location(&start);
                let (x, y) =
                    view.buffer_to_window_coords(gtk::TextWindowType::Widget, place.x(), place.y());
                let rectangle = gdk::Rectangle::new(x, y, place.width(), place.height());
                self.popover.set_pointing_to(Some(&rectangle));
                self.popover.popup();
            }
            _ => self.popover.popdown(),
        }
    }

    /// The parent calls this when it gets its size.
    pub(super) fn present(&self) {
        self.popover.present();
    }

    pub(super) fn unparent(&self) {
        self.popover.unparent();
    }
}

/// Sees each press before the view handles it.
fn press_watcher(is_touch: Rc<Cell<bool>>) -> gtk::EventControllerLegacy {
    let events = gtk::EventControllerLegacy::new();
    events.set_propagation_phase(gtk::PropagationPhase::Capture);
    events.connect_event(move |_, event| {
        match event.event_type() {
            gdk::EventType::TouchBegin => is_touch.set(true),
            gdk::EventType::ButtonPress => is_touch.set(false),
            _ => {}
        }
        glib::Propagation::Proceed
    });
    events
}
