// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphChatPickerDialog` widget: selects one or many chats of the Main list.

mod imp;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gio, glib};

use crate::session::{Chat, Session};

/// What the user confirmed.
#[derive(Debug)]
pub struct PickedChats {
    /// At least one chat, in the order of the selection.
    pub chats: Vec<Chat>,
    /// Text of the comment entry. It can be empty.
    pub comment: String,
}

glib::wrapper! {
    /// A list of the chats that the account can write to, with search and multiple
    /// selection.
    pub struct TelegraphChatPickerDialog(ObjectSubclass<imp::TelegraphChatPickerDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl TelegraphChatPickerDialog {
    /// Creates the dialog for the chats of the session.
    pub fn new(session: &Session, title: &str) -> Self {
        let dialog: Self = glib::Object::builder().property("title", title).build();
        dialog.imp().set_session(session);
        dialog
    }

    /// Adds a menu of options. The caller inserts the action group of its items.
    pub fn set_options_menu(&self, menu: &impl IsA<gio::MenuModel>) {
        let button = &self.imp().options_button;
        button.set_menu_model(Some(menu));
        button.set_visible(true);
    }

    /// Calls `callback` with the selection when the user sends. The dialog then closes.
    pub fn connect_send(&self, callback: impl Fn(PickedChats) + 'static) {
        self.imp().on_send.replace(Some(Box::new(callback)));
    }
}

/// Tells if the title has the text of the search. The case does not count.
fn matches_search(title: &str, search: &str) -> bool {
    title.to_lowercase().contains(&search.trim().to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_ignores_case_and_outer_spaces() {
        assert!(matches_search("Éléonore Team", " élé "));
        assert!(matches_search("Team", ""));
        assert!(!matches_search("Team", "teams"));
    }
}
