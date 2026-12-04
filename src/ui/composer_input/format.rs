// SPDX-License-Identifier: GPL-3.0-or-later

//! The `format` actions of the input, and their shortcuts.

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};
use telegraph_core::ComposerStyle;

use super::{TelegraphComposerInput, tags};
use crate::ui::link_dialog::TelegraphLinkDialog;

const LINK: &str = "link";
const CLEAR: &str = "clear";

/// Name of each action that applies or removes one style, and its shortcut.
const TOGGLES: [(&str, Option<&str>); 8] = [
    ("bold", Some("<Control>b")),
    ("italic", Some("<Control>i")),
    ("underline", Some("<Control>u")),
    ("strikethrough", Some("<Control><Shift>x")),
    ("spoiler", Some("<Control><Shift>p")),
    ("code", Some("<Control><Shift>m")),
    ("pre", None),
    // With Shift, many layouts report `>` for the period key.
    ("quote", Some("<Control><Shift>period|<Control>greater")),
];
const LINK_SHORTCUT: &str = "<Control>k";
const CLEAR_SHORTCUT: &str = "<Control><Shift>n";

fn toggled_style(name: &str) -> Option<ComposerStyle> {
    Some(match name {
        "bold" => ComposerStyle::Bold,
        "italic" => ComposerStyle::Italic,
        "underline" => ComposerStyle::Underline,
        "strikethrough" => ComposerStyle::Strikethrough,
        "spoiler" => ComposerStyle::Spoiler,
        "code" => ComposerStyle::Code,
        "pre" => ComposerStyle::Pre {
            language: String::new(),
        },
        "quote" => ComposerStyle::Quote { expandable: false },
        _ => return None,
    })
}

/// Adds the actions and the shortcuts to the input. Returns the actions.
pub(super) fn install(input: &TelegraphComposerInput) -> gio::SimpleActionGroup {
    let actions = gio::SimpleActionGroup::new();
    for (name, _) in TOGGLES {
        add_action(&actions, input, name, true, move |input| {
            toggle(input, name);
        });
    }
    add_action(&actions, input, LINK, true, edit_link);
    add_action(&actions, input, CLEAR, false, clear);
    input.insert_action_group("format", Some(&actions));

    let shortcuts = gtk::ShortcutController::new();
    let others = [(LINK, Some(LINK_SHORTCUT)), (CLEAR, Some(CLEAR_SHORTCUT))];
    for (name, trigger) in TOGGLES.into_iter().chain(others) {
        let Some(trigger) = trigger else { continue };
        shortcuts.add_shortcut(gtk::Shortcut::new(
            gtk::ShortcutTrigger::parse_string(trigger),
            Some(gtk::NamedAction::new(&format!("format.{name}"))),
        ));
    }
    input.add_controller(shortcuts);
    actions
}

/// A stateful action shows a check mark in the menu and a pressed button.
fn add_action(
    actions: &gio::SimpleActionGroup,
    input: &TelegraphComposerInput,
    name: &str,
    is_stateful: bool,
    run: impl Fn(&TelegraphComposerInput) + 'static,
) {
    let action = if is_stateful {
        gio::SimpleAction::new_stateful(name, None, &false.to_variant())
    } else {
        gio::SimpleAction::new(name, None)
    };
    action.connect_activate(glib::clone!(
        #[weak]
        input,
        move |_, _| run(&input)
    ));
    actions.add_action(&action);
}

/// Formats need a selection. The state tells if all of the selection has the style.
pub(super) fn update(input: &TelegraphComposerInput, actions: &gio::SimpleActionGroup) {
    let selection = input.buffer().selection_bounds();
    for name in actions.list_actions() {
        let Some(action) = actions
            .lookup_action(&name)
            .and_downcast::<gio::SimpleAction>()
        else {
            continue;
        };
        action.set_enabled(selection.is_some());
        if action.state().is_some() {
            let is_active = selection
                .as_ref()
                .is_some_and(|(start, end)| tags::covers(start, end, &name));
            action.set_state(&is_active.to_variant());
        }
    }
}

// ponytail: formats apply to a selection only. Add pending styles for the next typed
// text if users ask for them.
fn toggle(input: &TelegraphComposerInput, name: &str) {
    let buffer = input.buffer();
    let (Some((start, end)), Some(style)) = (buffer.selection_bounds(), toggled_style(name)) else {
        return;
    };
    let is_active = tags::covers(&start, &end, name);
    tags::remove(&buffer, &start, &end, Some(name));
    if !is_active {
        tags::apply(input.upcast_ref(), &start, &end, &style);
    }
    input.imp().on_selection_changed();
}

fn clear(input: &TelegraphComposerInput) {
    let buffer = input.buffer();
    let Some((start, end)) = buffer.selection_bounds() else {
        return;
    };
    tags::remove(&buffer, &start, &end, None);
    input.imp().on_selection_changed();
}

/// Asks for the address of the selected text. An empty address removes the link.
fn edit_link(input: &TelegraphComposerInput) {
    let buffer = input.buffer();
    let Some((start, end)) = buffer.selection_bounds() else {
        return;
    };
    let url = match tags::first_style(&start, &end, LINK) {
        Some(ComposerStyle::Link { url }) => url,
        _ => String::new(),
    };
    // Marks stay on the same text if the buffer changes while the dialog is open.
    let start = buffer.create_mark(None, &start, true);
    let end = buffer.create_mark(None, &end, false);
    glib::spawn_future_local(glib::clone!(
        #[weak]
        input,
        async move {
            let answer = TelegraphLinkDialog::choose_url(&input, &url).await;
            let from = buffer.iter_at_mark(&start);
            let to = buffer.iter_at_mark(&end);
            if let Some(url) = answer {
                tags::remove(&buffer, &from, &to, Some(LINK));
                if !url.is_empty() {
                    tags::apply(input.upcast_ref(), &from, &to, &ComposerStyle::Link { url });
                }
                input.imp().on_selection_changed();
            }
            buffer.delete_mark(&start);
            buffer.delete_mark(&end);
            input.grab_focus();
        }
    ));
}
