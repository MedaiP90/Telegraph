// SPDX-License-Identifier: GPL-3.0-or-later

//! The menu of a message. Its items activate the `message` actions with the message ID.

use gettextrs::gettext;
use gtk::gio;
use gtk::prelude::*;
use telegraph_core::MenuItem;

/// Name of the action group of the message actions.
pub const ACTION_GROUP: &str = "message";

/// Returns the menu of a message. `None` if no item has an action.
pub fn menu_model(items: &[MenuItem], message_id: i64) -> Option<gio::Menu> {
    let changes = gio::Menu::new();
    let removal = gio::Menu::new();
    for &item in items {
        let Some((label, action)) = entry(item) else {
            continue;
        };
        let menu_item = gio::MenuItem::new(Some(&label), None);
        let action = format!("{ACTION_GROUP}.{action}");
        menu_item.set_action_and_target_value(Some(&action), Some(&message_id.to_variant()));
        let section = if item == MenuItem::Delete {
            &removal
        } else {
            &changes
        };
        section.append_item(&menu_item);
    }
    if changes.n_items() == 0 && removal.n_items() == 0 {
        return None;
    }
    let menu = gio::Menu::new();
    menu.append_section(None, &changes);
    menu.append_section(None, &removal);
    Some(menu)
}

/// Returns the label and the action name of an item. `None` while the action does not
/// exist: the menu then hides the item. The task of each action adds it here.
fn entry(item: MenuItem) -> Option<(String, &'static str)> {
    match item {
        MenuItem::Reply => Some((gettext("_Reply"), "reply")),
        MenuItem::Edit => Some((gettext("_Edit"), "edit")),
        MenuItem::CopyText => Some((gettext("_Copy Text"), "copy-text")),
        MenuItem::CopyLink => Some((gettext("Copy _Link"), "copy-link")),
        MenuItem::Forward => Some((gettext("_Forward"), "forward")),
        MenuItem::Select => Some((gettext("_Select"), "select")),
        MenuItem::Delete => Some((gettext("_Delete"), "delete")),
        MenuItem::Pin | MenuItem::Unpin => None,
    }
}
