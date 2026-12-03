// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphComposerInput`.

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib};

#[derive(Debug, Default)]
pub struct TelegraphComposerInput;

#[glib::object_subclass]
impl ObjectSubclass for TelegraphComposerInput {
    const NAME: &'static str = "TelegraphComposerInput";
    type Type = super::TelegraphComposerInput;
    type ParentType = gtk::TextView;
}

impl ObjectImpl for TelegraphComposerInput {
    fn constructed(&self) {
        self.parent_constructed();
        let keys = gtk::EventControllerKey::new();
        // The text view inserts a line for Enter, so the controller must run first.
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let input = self.obj().downgrade();
        keys.connect_key_pressed(move |keys, key, _, modifiers| {
            match input.upgrade() {
                Some(input) if is_send_key(key, modifiers) => {
                    // An input method uses Enter to accept its own text.
                    let is_for_input_method = keys
                        .current_event()
                        .is_some_and(|event| input.im_context_filter_keypress(event));
                    if !is_for_input_method {
                        // The action is disabled while there is no text.
                        let _ = input.activate_action("composer.send", None);
                    }
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
        self.obj().add_controller(keys);
    }
}

impl WidgetImpl for TelegraphComposerInput {}
impl TextViewImpl for TelegraphComposerInput {}

/// Enter without a modifier sends. With a modifier, the text view gets the key.
fn is_send_key(key: gdk::Key, modifiers: gdk::ModifierType) -> bool {
    let line_modifiers = gdk::ModifierType::SHIFT_MASK
        | gdk::ModifierType::CONTROL_MASK
        | gdk::ModifierType::ALT_MASK;
    matches!(
        key,
        gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::ISO_Enter
    ) && !modifiers.intersects(line_modifiers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_plain_enter_sends() {
        let none = gdk::ModifierType::empty();
        assert!(is_send_key(gdk::Key::Return, none));
        assert!(is_send_key(gdk::Key::KP_Enter, none));
        assert!(!is_send_key(
            gdk::Key::Return,
            gdk::ModifierType::SHIFT_MASK
        ));
        assert!(!is_send_key(gdk::Key::a, none));
    }
}
