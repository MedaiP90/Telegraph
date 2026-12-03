// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphSidebar` widget: the page with the chat list.

mod imp;

use adw::subclass::prelude::*;
use gtk::glib;
use gtk::prelude::*;
use telegraph_core::ChatListId;

use crate::session::Session;

glib::wrapper! {
    /// Shows the Main chat list. `active-chat` is the chat that the user selected.
    pub struct TelegraphSidebar(ObjectSubclass<imp::TelegraphSidebar>)
        @extends adw::NavigationPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

/// Direction of a keyboard move in the chat list.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Step {
    Next,
    Previous,
}

impl TelegraphSidebar {
    /// Shows the chats of the session.
    pub fn set_session(&self, session: &Session) {
        self.imp().session.replace(Some(session.clone()));
        let chats = session.chat_list(ChatListId::Main);
        self.imp().selection.set_model(Some(&chats));
    }

    /// Selects the chat before or after the selected one, and scrolls to it.
    pub fn select_neighbor(&self, step: Step) {
        let imp = self.imp();
        let selected = Some(imp.selection.selected())
            .filter(|&position| position != gtk::INVALID_LIST_POSITION);
        let Some(position) = neighbor(selected, imp.selection.n_items(), step) else {
            return;
        };
        imp.selection.set_selected(position);
        imp.list_view
            .scroll_to(position, gtk::ListScrollFlags::NONE, None);
    }

    /// Removes the selection and the active chat.
    pub fn clear_selection(&self) {
        // The active chat goes first, so a list change cannot select it again.
        self.imp().set_active_chat(None);
        self.imp()
            .selection
            .set_selected(gtk::INVALID_LIST_POSITION);
    }
}

/// Returns the position to select. The ends of the list do not wrap.
///
/// Without a selection, `Next` starts at the top and `Previous` at the bottom.
fn neighbor(selected: Option<u32>, length: u32, step: Step) -> Option<u32> {
    let last = length.checked_sub(1)?;
    Some(match (selected, step) {
        (None, Step::Next) => 0,
        (None, Step::Previous) => last,
        (Some(position), Step::Next) => position.saturating_add(1).min(last),
        (Some(position), Step::Previous) => position.saturating_sub(1),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbor_moves_and_stops_at_the_ends() {
        assert_eq!(neighbor(Some(1), 3, Step::Next), Some(2));
        assert_eq!(neighbor(Some(2), 3, Step::Next), Some(2));
        assert_eq!(neighbor(Some(1), 3, Step::Previous), Some(0));
        assert_eq!(neighbor(Some(0), 3, Step::Previous), Some(0));
    }

    #[test]
    fn neighbor_without_selection_starts_at_an_end() {
        assert_eq!(neighbor(None, 3, Step::Next), Some(0));
        assert_eq!(neighbor(None, 3, Step::Previous), Some(2));
    }

    #[test]
    fn neighbor_of_an_empty_list_is_none() {
        assert_eq!(neighbor(None, 0, Step::Next), None);
    }
}
