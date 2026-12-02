// SPDX-License-Identifier: GPL-3.0-or-later

//! Behavior that the entry forms of the login pages share.

use adw::prelude::*;

use super::code_page::CodeInput;
use super::next_button::TelegraphNextButton;

/// Style class that marks an entry with a rejected value.
pub const ERROR_CLASS: &str = "error";

/// Blocks the form and shows progress while `busy` is true.
pub fn show_form_busy(
    busy: bool,
    form: &gtk::ListBox,
    next_button: &TelegraphNextButton,
    entry: &adw::EntryRow,
) {
    form.set_sensitive(!busy);
    next_button.set_busy(busy);
    // An insensitive form loses the keyboard focus. Give it back after the request.
    if !busy {
        entry.grab_focus_without_selecting();
    }
}

/// Removes from the code entry what the input does not accept.
///
/// Returns `None` if the text changed: the `changed` signal then runs the caller again.
/// Otherwise, returns true if the code has all its digits.
pub fn clean_code(code_row: &adw::EntryRow, input: CodeInput) -> Option<bool> {
    let text = code_row.text();
    let code = input.sanitize(&text);
    if code != text {
        code_row.set_text(&code);
        code_row.set_position(-1);
        return None;
    }
    if !code.is_empty() {
        code_row.remove_css_class(ERROR_CLASS);
    }
    Some(input.is_complete(&code))
}

/// Clears a wrong code and marks the entry.
pub fn reject_code(code_row: &adw::EntryRow) {
    code_row.set_text("");
    code_row.add_css_class(ERROR_CLASS);
}
