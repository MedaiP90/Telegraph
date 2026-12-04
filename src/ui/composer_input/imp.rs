// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphComposerInput`.

use std::cell::OnceCell;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, gio, glib};

use super::touch_toolbar::TouchToolbar;
use super::{clipboard, format, tags};

const FORMAT_MENU_RESOURCE: &str = "/io/github/MedaiP90/Telegraph/ui/format_menu.ui";

#[derive(Debug, Default)]
pub struct TelegraphComposerInput {
    actions: OnceCell<gio::SimpleActionGroup>,
    toolbar: OnceCell<TouchToolbar>,
}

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
                // Up in an empty input changes the last message of the account.
                Some(input)
                    if key == gdk::Key::Up
                        && modifiers.is_empty()
                        && input.buffer().char_count() == 0 =>
                {
                    let _ = input.activate_action("composer.edit-last", None);
                    glib::Propagation::Stop
                }
                // Ctrl+Up and Ctrl+Down choose the message to answer.
                Some(input) if reply_action(key, modifiers).is_some() => {
                    if let Some(action) = reply_action(key, modifiers) {
                        let _ = input.activate_action(action, None);
                    }
                    glib::Propagation::Stop
                }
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
        self.set_up_formats();
        tags::follow_theme(self.obj().upcast_ref());
    }

    fn dispose(&self) {
        if let Some(toolbar) = self.toolbar.get() {
            toolbar.unparent();
        }
    }
}

impl WidgetImpl for TelegraphComposerInput {
    fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
        self.parent_size_allocate(width, height, baseline);
        if let Some(toolbar) = self.toolbar.get() {
            toolbar.present();
        }
    }
}

impl TextViewImpl for TelegraphComposerInput {
    fn copy_clipboard(&self) {
        clipboard::copy(self.obj().upcast_ref());
    }

    fn cut_clipboard(&self) {
        let view = self.obj();
        clipboard::copy(view.upcast_ref());
        view.buffer().delete_selection(true, view.is_editable());
    }

    fn paste_clipboard(&self) {
        clipboard::paste(self.obj().upcast_ref());
    }
}

impl TelegraphComposerInput {
    /// Adds the format actions, the context menu section, and the touch buttons.
    fn set_up_formats(&self) {
        let input = self.obj();
        self.actions.get_or_init(|| format::install(&input));

        let builder = gtk::Builder::from_resource(FORMAT_MENU_RESOURCE);
        let menu: gio::MenuModel = builder
            .object("format_menu")
            .expect("the resource has the format menu");
        input.set_extra_menu(Some(&menu));
        let popover: gtk::Popover = builder
            .object("format_popover")
            .expect("the resource has the format popover");
        self.toolbar
            .get_or_init(|| TouchToolbar::new(input.upcast_ref(), popover));

        let buffer = input.buffer();
        let weak = input.downgrade();
        buffer.connect_mark_set(move |_, _, _| {
            if let Some(input) = weak.upgrade() {
                input.imp().on_selection_changed();
            }
        });
        // A deletion can remove the selection without a mark change.
        let weak = input.downgrade();
        buffer.connect_changed(move |_| {
            if let Some(input) = weak.upgrade() {
                input.imp().on_selection_changed();
            }
        });
        self.on_selection_changed();
    }

    pub(super) fn on_selection_changed(&self) {
        let input = self.obj();
        if let Some(actions) = self.actions.get() {
            format::update(&input, actions);
        }
        if let Some(toolbar) = self.toolbar.get() {
            toolbar.update(input.upcast_ref());
        }
    }
}

fn reply_action(key: gdk::Key, modifiers: gdk::ModifierType) -> Option<&'static str> {
    match key {
        _ if modifiers != gdk::ModifierType::CONTROL_MASK => None,
        gdk::Key::Up => Some("composer.reply-older"),
        gdk::Key::Down => Some("composer.reply-newer"),
        _ => None,
    }
}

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
